use std::io::Cursor;

use anyhow::{bail, Context, Result};
use ndarray::Array3;
use re_sdk::{external::arrow::datatypes::ToByteSlice, RecordingStream};
use re_types::{archetypes, datatypes};
use tracing::{debug, instrument, trace};
use v4l::io::traits::CaptureStream;
use v4l::parameters::Capabilities;
use v4l::prelude::*;
use v4l::video::capture::Parameters;
use v4l::video::Capture;
use v4l::Device;
use v4l::{buffer::Type, io::traits::Stream};

// Import libbayer types and functions.
use bayer::{run_demosaic, BayerDepth, Demosaic, RasterMut, CFA};

struct LidarCapture;
pub struct DepthMap;

pub struct FrameCapture {
    pub rgb: Option<Array3<u8>>,
    pub depth: DepthMap,
    camera: Camera,
    lidar: LidarCapture,
}

pub struct Camera {
    pub settings: CameraSettings,
    pub device: Device,
    stream: MmapStream<'static>,
    width: usize,
    height: usize,
    current_frame: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct CameraSettings {
    pub device: usize,
}
#[derive(Clone, Copy, Debug)]
pub struct LidarSettings;

impl Default for CameraSettings {
    fn default() -> Self {
        Self { device: 0 }
    }
}

// TODO: rewrite this entire camera shit

impl FrameCapture {
    #[instrument]
    pub fn new(camera_settings: CameraSettings, _lidar_settings: LidarSettings) -> Result<Self> {
        debug!("initialising camera");
        // Open the camera; we expect it to output raw Bayer (e.g. "RG10") data.
        let mut dev =
            v4l::Device::new(camera_settings.device).context("failed to initialise camera")?;
        let mut stream = v4l::io::mmap::Stream::new(&mut dev, Type::VideoCapture)
            .context("failed to create buffer stream")?;

        stream.start().context("failed to start camera stream")?;

        let fmt = dev.format().context("failed to get format")?;
        let width = fmt.width as usize;
        let height = fmt.height as usize;
        // For raw Bayer processing, we leave the native format untouched.
        Ok(Self {
            rgb: None,
            depth: DepthMap {},
            camera: Camera {
                device: dev,
                stream,
                settings: camera_settings,
                width,
                height,
                current_frame: 0,
            },
            lidar: LidarCapture {},
        })
    }

    /// Fetch a frame and run demosaicing using libbayer.
    #[instrument(skip_all)]
    pub fn fetch_frame(&mut self) -> Result<()> {
        trace!("fetching frame");

        // Capture one frame.
        let (buf, _meta) = self
            .camera
            .stream
            .next()
            .context("failed to capture frame")?;

        // For raw Bayer (10-bit) data stored as 16-bit words, we expect the buffer length to be:
        // width * height * 2 bytes.
        if buf.len() != self.camera.width * self.camera.height * 2 {
            bail!(
                "captured buffer size ({}) does not match expected raw Bayer size ({} bytes)",
                buf.len(),
                self.camera.width * self.camera.height * 2
            );
        }

        // Interpret the raw bytes as u16 values.
        let raw_pixels: Vec<u16> = buf
            .chunks_exact(2) // Ensure we're working with pairs of bytes
            .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]])) // Convert to u16
            .collect();

        let rgb_buffer = convert_rg10_to_rgb8(&raw_pixels, self.camera.width, self.camera.height);
        let arr = Array3::from_shape_vec(
            (self.camera.height - 1, self.camera.width - 1, 3),
            rgb_buffer,
        )
        .context("failed to create ndarray from demosaiced data")?;

        // // Prepare an output buffer for the demosaiced image (3 channels, 8 bits each).
        // let mut out_buf = vec![0u8; 2 * 3 * self.camera.width * self.camera.height];
        // let mut dst = RasterMut::new(
        //     self.camera.width,
        //     self.camera.height,
        //     bayer::RasterDepth::Depth16,
        //     &mut out_buf,
        // );
        //
        // // Run the demosaicing algorithm.
        // // Here we use a linear demosaicing method on an 8-bit input with an RGGB CFA.
        // run_demosaic(
        //     &mut Cursor::new(buf),
        //     BayerDepth::Depth16LE,
        //     CFA::RGGB,
        //     Demosaic::Linear,
        //     &mut dst,
        // )
        // .context("demosaicing failed")?;
        // let final_b = rgb16to8(out_buf.as_slice(), self.camera.width, self.camera.height);
        // let arr = Array3::from_shape_vec((self.camera.height, self.camera.width, 3), final_b)
        //     .context("failed to create ndarray from demosaiced data")?;

        self.rgb = Some(arr);
        debug!("done fetching frame");
        Ok(())
    }

    /// Process the current frame (placeholder for further processing).
    #[instrument(skip_all)]
    pub fn process_frame(&mut self) -> Result<()> {
        Ok(())
    }

    /// Log the current frame via the recording stream.
    #[instrument(skip_all)]
    pub fn log(&mut self, rec: &RecordingStream) -> Result<()> {
        if let Some(rgb) = self.rgb.take() {
            // self.camera.current_frame += 1;
            // if self.camera.current_frame % 3 == 0 {
            //     self.camera.current_frame = 0;
            // Convert the ndarray to an archetype image (expecting BGR color order).
            let image =
                archetypes::Image::from_color_model_and_tensor(datatypes::ColorModel::RGB, rgb)
                    .expect("failed to convert frame to archetype image");
            rec.log("world/camera/rgb", &image)?;
            // }
        }
        Ok(())
    }
}

fn gamma_correct(value: u16) -> u8 {
    let normalized = value as f32 / 1023.0;
    let corrected = normalized.powf(1.0 / 2.2) * 255.0; // Apply gamma correction
    corrected as u8
}
// 10-bit to 8-bit scaling function
fn scale_10bit_rgb(r: u16, g: u16, b: u16) -> (u8, u8, u8) {
    (gamma_correct(r), gamma_correct(g), gamma_correct(b))
}
// Simple white balance correction (tune these values based on your camera's characteristics)
fn white_balance(r: u8, g: u8, b: u8) -> (u8, u8, u8) {
    let r_gain = 1.1; // Red balance gain
    let g_gain = 1.0; // Green balance gain (green is usually dominant, so we leave this at 1)
    let b_gain = 1.3; // Blue balance gain

    let r = ((r as f32 * r_gain).min(255.0)) as u8;
    let g = ((g as f32 * g_gain).min(255.0)) as u8;
    let b = ((b as f32 * b_gain).min(255.0)) as u8;

    (r, g, b)
}

// Function to convert RG10 Bayer buffer to RGB8
//
fn rgb16to8(buf: &[u8], width: usize, height: usize) -> Vec<u8> {
    buf.chunks(6)
        .map(|x| {
            let r = (gamma_correct(u16::from_ne_bytes([x[0], x[1]])) as f32 * 1.1).min(255.) as u8;
            let g = (gamma_correct(u16::from_ne_bytes([x[2], x[3]])) as f32 * 1.).min(255.) as u8;
            let b = (gamma_correct(u16::from_ne_bytes([x[4], x[5]])) as f32 * 1.2).min(255.) as u8;
            [r, g, b]
        })
        .flatten()
        .collect()
}

fn convert_rg10_to_rgb8(bayer_buffer: &[u16], width: usize, height: usize) -> Vec<u8> {
    let mut rgb_buffer: Vec<u8> = Vec::with_capacity(width - 1 * height - 1 * 3);

    for y in 0..height - 1 {
        for x in 0..width - 1 {
            // Get the index of the current RGGB pixel in the Bayer buffer
            let index = (y * width) + x;
            // Extract RGGB components from the Bayer buffer
            let top_l = bayer_buffer[index];
            let top_r = bayer_buffer[index + 1];
            let btm_l = bayer_buffer[index + width];
            let btm_r = bayer_buffer[index + width + 1];
            // R G R G
            // G B G B
            // R G R G
            // G B G B
            let (r, g, b) = match (x % 2, y % 2) {
                (0, 0) => {
                    let r = top_l;
                    let b = btm_r;
                    let g = ((top_r as u32 + btm_l as u32) / 2) as u16;
                    (r, g, b)
                }
                (0, 1) => {
                    let r = btm_l;
                    let b = top_r;
                    let g = ((top_l as u32 + btm_r as u32) / 2) as u16;
                    (r, g, b)
                }
                (1, 0) => {
                    let r = top_r;
                    let b = btm_l;
                    let g = ((top_l as u32 + btm_r as u32) / 2) as u16;
                    (r, g, b)
                }
                (1, 1) => {
                    let r = btm_r;
                    let b = top_l;
                    let g = ((top_r as u32 + btm_l as u32) / 2) as u16;
                    (r, g, b)
                }
                _ => unreachable!(),
            };
            let (r, g, b) = scale_10bit_rgb(r, g, b);

            let (r, g, b) = white_balance(r, g, b);

            // Push the RGB values to the final buffer
            rgb_buffer.push(r);
            rgb_buffer.push(g);
            rgb_buffer.push(b);
        }
    }

    rgb_buffer
}
