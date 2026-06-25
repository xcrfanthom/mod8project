use anyhow::{anyhow, Context, Result};
use hailort::{Device, Hef, ConfiguredNetworkGroup, InputVStream, OutputVStream};
use ndarray::Array4;
use std::sync::Mutex;

pub struct HailoModel {
    network_group: Mutex<ConfiguredNetworkGroup>,
    input_vstream: InputVStream,
    output_vstream: OutputVStream,
    input_scale: f32,
    input_zero_point: f32,
    output_scale: f32,
    output_zero_point: f32,
}

impl HailoModel {
    pub fn new(hef_path: &str, device: &Device) -> Result<Self> {
        let hef = Hef::load(hef_path)
            .with_context(|| format!("Failed to load HEF from {}", hef_path))?;

        let net_group_name = hef
            .network_groups_names()
            .get(0)
            .ok_or_else(|| anyhow!("HEF contains no network groups"))?
            .clone();

        let mut network_group = device
            .create_configured_network_group(&hef, &net_group_name)
            .context("Failed to create configured network group")?;

        let (input_info, _) = network_group
            .get_input_vstream_infos()
            .context("Failed to get input vstream infos")?;
        let in_quant = input_info.quant_info();
        let input_scale = in_quant.scale();
        let input_zero_point = in_quant.zero_point();

        let (output_info, _) = network_group
            .get_output_vstream_infos()
            .context("Failed to get output vstream infos")?;
        let out_quant = output_info.quant_info();
        let output_scale = out_quant.scale();
        let output_zero_point = out_quant.zero_point();

        let input_vstream = network_group
            .create_input_vstream(&input_info, None)
            .context("Failed to create input vstream")?;
        let output_vstream = network_group
            .create_output_vstream(&output_info, None)
            .context("Failed to create output vstream")?;

        network_group.activate().context("Failed to activate network group")?;

        Ok(HailoModel {
            network_group: Mutex::new(network_group),
            input_vstream,
            output_vstream,
            input_scale,
            input_zero_point,
            output_scale,
            output_zero_point,
        })
    }

    pub fn run(&mut self, input: Array4<f32>) -> Result<Vec<f32>> {
        let shape = input.shape();
        assert_eq!(shape, &[1, 3, 224, 224], "Expected NCHW 1x3x224x224 input");

        let c = 3usize;
        let h = 224usize;
        let w = 224usize;

        let mut input_u8 = vec![0u8; h * w * c];
        for y in 0..h {
            for x in 0..w {
                for ch in 0..c {
                    let val = input[[0, ch, y, x]];
                    let q = ((val / self.input_scale) + self.input_zero_point)
                        .round()
                        .clamp(0.0, 255.0) as u8;
                    input_u8[y * w * c + x * c + ch] = q;
                }
            }
        }

        let mut net = self.network_group.lock().unwrap();
        self.input_vstream
            .write(&input_u8)
            .context("Failed to write input vstream")?;

        let output_shape = net.output_shape();
        let out_len: usize = output_shape.iter().product();
        let mut output_u8 = vec![0u8; out_len];
        self.output_vstream
            .read(&mut output_u8)
            .context("Failed to read output vstream")?;

        let logits: Vec<f32> = output_u8
            .into_iter()
            .map(|q| {
                let q = q as f32;
                (q - self.output_zero_point) * self.output_scale
            })
            .collect();

        Ok(logits)
    }
}

pub fn detect_hailo_device() -> Result<Option<Device>> {
    let devices = Device::scan().context("Hailo device scan failed")?;
    Ok(devices.into_iter().next())
}