use anyhow::{Context, Result};
use ndarray::Array4;
use ort::{inputs, session::Session};
use ort::value::Tensor;

pub struct OnnxModel {
    session: Session,
}

impl OnnxModel {
    pub fn new(model_path: &str) -> Result<Self> {
        let session = Session::builder()
            .context("Failed to create session builder")?
            .commit_from_file(model_path)
            .with_context(|| format!("Failed to load ONNX model from {}", model_path))?;
        Ok(OnnxModel { session })
    }

    pub fn run(&mut self, input: Array4<f32>) -> Result<Vec<f32>> {
        let input_tensor = Tensor::from_array(input)?;
        let outputs = self.session.run(inputs![input_tensor])?;
        let (_shape, data) = outputs[0]
            .try_extract_tensor::<f32>()
            .context("Failed to extract output tensor")?;
        Ok(data.to_vec())
    }
}