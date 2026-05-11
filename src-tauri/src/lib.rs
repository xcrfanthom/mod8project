/* Deployment on PC */
// use onnxruntime::{
//     environment::Environment, ndarray::Array, tensor::OrtOwnedTensor, GraphOptimizationLevel,
//     LoggingLevel,
// };
// use std::sync::LazyLock;
// use tokio::task;

// type Error = Box<dyn std::error::Error + Send + Sync>;

// static ENV: LazyLock<Environment> = LazyLock::new(|| {
//     Environment::builder()
//         .with_name("llm-poc")
//         .with_log_level(LoggingLevel::Warning)
//         .build()
//         .expect("Failed to build the ONNX Runtime environment")
// });

// const MODEL_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/models/mobilenetv2-7.onnx");

// #[tauri::command]
// async fn run_inference(image_data: Vec<u8>) -> Result<String, String> {
//     let result = task::spawn_blocking(move || infer_from_image_data(&image_data))
//         .await
//         .map_err(|e| format!("Task panicked: {e}"))?;
//     result.map_err(|e| e.to_string())
// }

// fn preprocess_image(img_data: &[u8]) -> Result<Array<f32, ndarray::IxDyn>, Error> {
//     let img = image::load_from_memory(img_data)?.to_rgb8();
//     let resized = image::imageops::resize(
//         &img,
//         224,
//         224,
//         image::imageops::FilterType::Nearest,
//     );

//     let mut array = Array::zeros((3, 224, 224));
//     for (x, y, pixel) in resized.enumerate_pixels() {
//         for c in 0..3 {
//             let value = pixel.0[c] as f32 / 255.0;
//             array[[c, y as usize, x as usize]] = value;
//         }
//     }

//     let batch = array.insert_axis(ndarray::Axis(0)).into_dyn();
//     Ok(batch)
// }

// fn infer_from_image_data(image_data: &[u8]) -> Result<String, Error> {
//     let tensor = preprocess_image(image_data)?;

//     let mut session = ENV
//         .new_session_builder()?
//         .with_optimization_level(GraphOptimizationLevel::Basic)?
//         .with_number_threads(1)?
//         .with_model_from_file(MODEL_PATH)?;

//     let outputs: Vec<OrtOwnedTensor<f32, _>> = session.run(vec![tensor])?;

//     let scores = outputs[0]
//         .view()
//         .into_dimensionality::<ndarray::Ix2>()?;
//     let row = scores.row(0);
//     let (class_idx, confidence) = row
//         .indexed_iter()
//         .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap())
//         .unwrap();

//     Ok(format!(
//         "Top predicted class: {} (confidence: {:.4})",
//         class_idx, confidence
//     ))
// }

// #[cfg_attr(mobile, tauri::mobile_entry_point)]
// pub fn run() {
//     tauri::Builder::default()
//         .invoke_handler(tauri::generate_handler![run_inference])
//         .run(tauri::generate_context!())
//         .expect("error while running tauri application");
// }


/* Deployment on Hailo Kit */
use hailors::HailoDevice;
use std::sync::LazyLock;
use tokio::task;

type Error = Box<dyn std::error::Error + Send + Sync>;

// Use a static device to avoid reloading the HEF on every command call
static HAILO_DEVICE: LazyLock<HailoDevice> = LazyLock::new(|| {
    HailoDevice::new(concat!(env!("CARGO_MANIFEST_DIR"), "/models/mobilenetv2.hef"))
        .expect("Failed to initialize Hailo NPU or load HEF")
});

#[tauri::command]
pub async fn run_inference(image_data: Vec<u8>) -> Result<String, String> {
    let result = task::spawn_blocking(move || infer_on_npu(&image_data))
        .await
        .map_err(|e| format!("Task panicked: {e}"))?;
    result.map_err(|e| e.to_string())
}

fn preprocess_image(img_data: &[u8]) -> Result<Vec<u8>, Error> {
    let img = image::load_from_memory(img_data)?.to_rgb8();
    let resized = image::imageops::resize(
        &img,
        224, // Model input width
        224, // Model input height
        image::imageops::FilterType::Nearest,
    );
    // Hailo typically takes raw u8 interleaved RGB data
    Ok(resized.into_raw())
}

fn infer_on_npu(image_data: &[u8]) -> Result<String, Error> {
    let input_buffer = preprocess_image(image_data)?;

    // Verify input size matches expected frame size from HEF
    if input_buffer.len() != HAILO_DEVICE.input_frame_size {
        return Err("Input data size mismatch".into());
    }

    // Write data to NPU
    HAILO_DEVICE.write_input(&input_buffer)?;

    // Read and parse output. 
    // Note: Adjust the output parsing (e.g., YoloDetection or Classification) 
    // based on your specific HEF requirements.
    let output = HAILO_DEVICE.read_output_raw()?; 

    // Find top class (example for classification)
    let (class_idx, confidence) = output
        .iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap())
        .unwrap_or((0, &0.0));

    Ok(format!(
        "NPU Result - Class: {}, Confidence: {:.4}",
        class_idx, confidence
    ))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![run_inference])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}