#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod onnx;

#[cfg(feature = "hailo")]
mod hailo;

use anyhow::Result;
use base64::{engine::general_purpose::STANDARD, Engine};
use image::{ImageBuffer, Rgb};
use ndarray::Array4;
use ort::init;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::State;

enum Engine {
    Onnx {
        fatigue: onnx::OnnxModel,
        drunk: onnx::OnnxModel,
    },
    #[cfg(feature = "hailo")]
    Hailo {
        fatigue: hailo::HailoModel,
        drunk: hailo::HailoModel,
        _device: hailort::Device,
    },
}

struct AppState {
    engine: Mutex<Engine>,
}

fn preprocess_image(img_data: &[u8]) -> Result<Array4<f32>> {
    let img: ImageBuffer<Rgb<u8>, Vec<u8>> = image::load_from_memory(img_data)?.to_rgb8();
    let (orig_w, orig_h) = img.dimensions();

    const TARGET: u32 = 224;
    let scale = (TARGET as f32 / orig_w as f32).min(TARGET as f32 / orig_h as f32);
    let new_w = (orig_w as f32 * scale).round() as u32;
    let new_h = (orig_h as f32 * scale).round() as u32;
    let pad_w = (TARGET - new_w) / 2;
    let pad_h = (TARGET - new_h) / 2;

    let resized = image::imageops::resize(
        &img,
        new_w,
        new_h,
        image::imageops::FilterType::Triangle,
    );
    let mut canvas = ImageBuffer::from_pixel(TARGET, TARGET, Rgb([114, 114, 114]));
    for y in 0..new_h {
        for x in 0..new_w {
            canvas.put_pixel(x + pad_w, y + pad_h, *resized.get_pixel(x, y));
        }
    }

    let mut data = Vec::with_capacity(3 * TARGET as usize * TARGET as usize);
    for c in 0..3 {
        for y in 0..TARGET {
            for x in 0..TARGET {
                data.push(canvas.get_pixel(x, y)[c] as f32 / 255.0);
            }
        }
    }

    Ok(Array4::from_shape_vec(
        (1, 3, TARGET as usize, TARGET as usize),
        data,
    )?)
}

fn softmax(logits: &[f32]) -> Vec<f32> {
    let max_val = logits.iter().fold(f32::NEG_INFINITY, |a, &b| a.max(b));
    let exps: Vec<f32> = logits.iter().map(|&x| (x - max_val).exp()).collect();
    let sum: f32 = exps.iter().sum();
    exps.iter().map(|x| x / sum).collect()
}

#[derive(Debug, Serialize, Deserialize)]
struct ImpairmentResult {
    state: String,
    fatigue_label: String,
    fatigue_conf: f32,
    drunk_label: String,
    drunk_conf: f32,
}

#[tauri::command]
async fn classify_impairment(
    state: State<'_, AppState>,
    image_data: String,
) -> Result<ImpairmentResult, String> {
    let raw_bytes = STANDARD
        .decode(&image_data)
        .map_err(|e| format!("Invalid base64: {}", e))?;
    let tensor = preprocess_image(&raw_bytes)
        .map_err(|e| format!("Preprocessing error: {}", e))?;

    let mut engine = state.engine.lock().unwrap();

    let fatigue_logits = match &mut *engine {
        Engine::Onnx { fatigue, .. } => fatigue
            .run(tensor.clone())
            .map_err(|e| format!("Fatigue inference error: {}", e)),
        #[cfg(feature = "hailo")]
        Engine::Hailo { fatigue, .. } => fatigue
            .run(tensor.clone())
            .map_err(|e| format!("Fatigue inference error: {}", e)),
    }?;

    let drunk_logits = match &mut *engine {
        Engine::Onnx { drunk, .. } => drunk
            .run(tensor)
            .map_err(|e| format!("Drunk inference error: {}", e)),
        #[cfg(feature = "hailo")]
        Engine::Hailo { drunk, .. } => drunk
            .run(tensor)
            .map_err(|e| format!("Drunk inference error: {}", e)),
    }?;

    let fatigue_probs = softmax(&fatigue_logits);
    let fatigue_label = if fatigue_probs[0] > fatigue_probs[1] {
        "Drowsy".to_string()
    } else {
        "Non Drowsy".to_string()
    };
    let fatigue_conf = fatigue_probs[0].max(fatigue_probs[1]);

    let drunk_probs = softmax(&drunk_logits);
    let drunk_label = if drunk_probs[0] > drunk_probs[1] {
        "Drunk".to_string()
    } else {
        "Sober".to_string()
    };
    let drunk_conf = drunk_probs[0].max(drunk_probs[1]);

    let state_str = match (drunk_label.as_str(), fatigue_label.as_str()) {
        ("Drunk", "Drowsy") => "Drunk and Drowsy",
        ("Drunk", _) => "Drunk",
        (_, "Drowsy") => "Drowsy",
        _ => "Not Impaired",
    };

    Ok(ImpairmentResult {
        state: state_str.to_string(),
        fatigue_label,
        fatigue_conf,
        drunk_label,
        drunk_conf,
    })
}

fn create_engine() -> Engine {
    #[cfg(feature = "hailo")]
    {
        match hailo::detect_hailo_device() {
            Ok(Some(device)) => {
                println!("Hailo device found – loading HEF models.");
                let fatigue_model = hailo::HailoModel::new("models/yolo26n_drowsiness.hef", &device)
                    .expect("Failed to load fatigue HEF");
                let drunk_model = hailo::HailoModel::new("models/yolo26n_drunk.hef", &device)
                    .expect("Failed to load drunk HEF");
                return Engine::Hailo {
                    fatigue: fatigue_model,
                    drunk: drunk_model,
                    _device: device,
                };
            }
            Ok(None) => println!("No Hailo device detected."),
            Err(e) => eprintln!("Hailo device scan error: {}. Falling back to ONNX.", e),
        }
    }

    println!("Loading ONNX models.");
    let fatigue_model =
        onnx::OnnxModel::new("models/yolo26n_drowsiness.onnx").expect("Failed to load fatigue ONNX");
    let drunk_model =
        onnx::OnnxModel::new("models/yolo26n_drunk.onnx").expect("Failed to load drunk ONNX");

    Engine::Onnx {
        fatigue: fatigue_model,
        drunk: drunk_model,
    }
}

fn main() {
    init().with_name("tauri-onnx").commit();

    let engine = create_engine();

    tauri::Builder::default()
        .manage(AppState {
            engine: Mutex::new(engine),
        })
        .invoke_handler(tauri::generate_handler![classify_impairment])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}