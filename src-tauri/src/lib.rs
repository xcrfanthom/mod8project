// STABLE



// #![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// use anyhow::Result;
// use base64::engine::general_purpose::STANDARD;
// use base64::Engine;
// use image::{ImageBuffer, Rgb};
// use ndarray::Array4;
// use ort::{init, inputs, session::Session};
// use serde::{Deserialize, Serialize};
// use std::sync::Mutex;
// use tauri::State;

// struct AppState {
//     fatigue_session: Mutex<Session>,
//     drunk_session: Mutex<Session>,
// }

// #[derive(Debug, Serialize, Deserialize)]
// struct ImpairmentResult {
//     state: String,
//     fatigue_label: String,
//     fatigue_conf: f32,
//     drunk_label: String,
//     drunk_conf: f32,
// }

// fn preprocess_image(img_data: &[u8]) -> Result<Array4<f32>, anyhow::Error> {
//     let img: ImageBuffer<Rgb<u8>, Vec<u8>> = image::load_from_memory(img_data)?.to_rgb8();
//     let (orig_w, orig_h) = img.dimensions();

//     const TARGET: u32 = 224;
//     let scale: f32 = (TARGET as f32 / orig_w as f32).min(TARGET as f32 / orig_h as f32);
//     let new_w: u32 = (orig_w as f32 * scale).round() as u32;
//     let new_h: u32 = (orig_h as f32 * scale).round() as u32;
//     let pad_w: u32 = (TARGET - new_w) / 2;
//     let pad_h: u32 = (TARGET - new_h) / 2;

//     let resized: ImageBuffer<Rgb<u8>, Vec<u8>> = image::imageops::resize(&img, new_w, new_h, image::imageops::FilterType::Triangle);
//     let mut canvas: ImageBuffer<Rgb<u8>, Vec<u8>> = ImageBuffer::from_pixel(TARGET, TARGET, Rgb([114, 114, 114]));

//     for y in 0..new_h {
//         for x in 0..new_w {
//             let pixel: &Rgb<u8> = resized.get_pixel(x, y);
//             canvas.put_pixel(x + pad_w, y + pad_h, *pixel);
//         }
//     }

//     let mut data: Vec<f32> = Vec::with_capacity(3 * TARGET as usize * TARGET as usize);
//     for c in 0..3 {
//         for y in 0..TARGET {
//             for x in 0..TARGET {
//                 let pixel: &Rgb<u8> = canvas.get_pixel(x, y);
//                 let val: f32 = match c {
//                     0 => pixel[0] as f32 / 255.0,
//                     1 => pixel[1] as f32 / 255.0,
//                     2 => pixel[2] as f32 / 255.0,
//                     _ => unreachable!(),
//                 };
//                 data.push(val);
//             }
//         }
//     }

//     let array: ndarray::prelude::ArrayBase<ndarray::OwnedRepr<f32>, ndarray::prelude::Dim<[usize; 4]>, f32> = Array4::from_shape_vec((1, 3, TARGET as usize, TARGET as usize), data)?;
//     Ok(array)
// }

// fn run_inference(session: &mut Session, input: Array4<f32>) -> Result<Vec<f32>, anyhow::Error> {
//     let input_tensor: ort::value::Value<ort::value::TensorValueType<f32>> = ort::value::Tensor::from_array(input)?;
//     let outputs: ort::session::SessionOutputs<'_> = session.run(inputs![input_tensor])?;
//     let (_shape, data) = outputs[0].try_extract_tensor::<f32>()?;
//     let logits: Vec<f32> = data.to_vec();
//     Ok(logits)
// }

// fn softmax(logits: &[f32]) -> Vec<f32> {
//     let max_val: f32 = logits.iter().fold(f32::NEG_INFINITY, |a: f32, &b| a.max(b));
//     let exps: Vec<f32> = logits.iter().map(|&x| (x - max_val).exp()).collect();
//     let sum: f32 = exps.iter().sum();
//     exps.iter().map(|x: &f32| x / sum).collect()
// }

// #[tauri::command]
// async fn classify_impairment(
//     state: State<'_, AppState>,
//     image_data: String,
// ) -> Result<ImpairmentResult, String> {
//     let raw_bytes: Vec<u8> = STANDARD.decode(&image_data).map_err(|e| format!("Invalid base64: {}", e))?;
//     let tensor: ndarray::prelude::ArrayBase<ndarray::OwnedRepr<f32>, ndarray::prelude::Dim<[usize; 4]>, f32> = preprocess_image(&raw_bytes).map_err(|e| format!("Preprocessing error: {}", e))?;

//     let mut fatigue_guard: std::sync::MutexGuard<'_, Session> = state.fatigue_session.lock().unwrap();
//     let fatigue_logits: Vec<f32> = run_inference(&mut *fatigue_guard, tensor.clone())
//         .map_err(|e: anyhow::Error| format!("Fatigue inference error: {}", e))?;
//     drop(fatigue_guard);

//     let fatigue_probs: Vec<f32> = softmax(&fatigue_logits);
//     let fatigue_label: String = if fatigue_probs[0] > fatigue_probs[1] {
//         "Drowsy".to_string()
//     } else {
//         "Non Drowsy".to_string()
//     };
//     let fatigue_conf: f32 = fatigue_probs[0].max(fatigue_probs[1]);

//     let mut drunk_guard: std::sync::MutexGuard<'_, Session> = state.drunk_session.lock().unwrap();
//     let drunk_logits: Vec<f32> = run_inference(&mut *drunk_guard, tensor)
//         .map_err(|e: anyhow::Error| format!("Drunk inference error: {}", e))?;
//     drop(drunk_guard);

//     let drunk_probs: Vec<f32> = softmax(&drunk_logits);
//     let drunk_label: String = if drunk_probs[0] > drunk_probs[1] {
//         "Drunk".to_string()
//     } else {
//         "Sober".to_string()
//     };
//     let drunk_conf: f32 = drunk_probs[0].max(drunk_probs[1]);

//     let state_str: &str = match (drunk_label.as_str(), fatigue_label.as_str()) {
//         ("Drunk", "Drowsy") => "Drunk and Drowsy",
//         ("Drunk", _) => "Drunk",
//         (_, "Drowsy") => "Drowsy",
//         _ => "Not Impaired",
//     };

//     Ok(ImpairmentResult {
//         state: state_str.to_string(),
//         fatigue_label,
//         fatigue_conf,
//         drunk_label,
//         drunk_conf,
//     })
// }

// fn main() {
//     init()
//         .with_name("tauri-onnx")
//         .commit();

//     let fatigue_path: &str = "models/yolo26n_drowsiness.onnx";
//     let drunk_path: &str = "models/yolo26n_drunk.onnx";
//     let fatigue_session: Session = Session::builder()
//         .expect("Failed to create session builder")
//         .commit_from_file(fatigue_path)
//         .expect("Failed to load fatigue model");

//     let drunk_session = Session::builder()
//         .expect("Failed to create session builder")
//         .commit_from_file(drunk_path)
//         .expect("Failed to load drunk model");

//     let state = AppState {
//         fatigue_session: Mutex::new(fatigue_session),
//         drunk_session: Mutex::new(drunk_session),
//     };

//     tauri::Builder::default()
//         .manage(state)
//         .invoke_handler(tauri::generate_handler![classify_impairment])
//         .run(tauri::generate_context!())
//         .expect("error while running tauri application");
// }