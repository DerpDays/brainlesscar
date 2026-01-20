use std::{io::Write, time::Duration};

use anyhow::Result;
use futures_util::StreamExt;
use lidar::{LidarScan, Sensor};
use tokio_serial::{SerialPort, SerialPortBuilderExt};
use tokio_util::{
    bytes::{Buf, BytesMut},
    codec::{Decoder, Encoder, FramedRead},
};

mod lidar;

const DEFAULT_TTY: &str = "/dev/ttyTHS1";
const DEFAULT_BAUD: u32 = 230400;

struct LidarCodec {
    sensor: Sensor,
}

impl Decoder for LidarCodec {
    type Item = Vec<LidarScan>;
    type Error = std::io::Error;

    fn decode(&mut self, src: &mut BytesMut) -> Result<Option<Self::Item>, Self::Error> {
        println!("Received decoder event");
        if !src.is_empty() {
            println!("Received bytes: {:?}", src);
        } else {
            return Ok(None);
        }
        if let Some(scans) = self.sensor.parse_packets(&src) {
            let len = src.len(); // or however many bytes were used
            src.advance(len); // advance the buffer to consume used bytes
            return Ok(Some(scans));
        }
        Ok(None)
    }
}

impl Encoder<String> for LidarCodec {
    type Error = std::io::Error;

    fn encode(&mut self, _item: String, _dst: &mut BytesMut) -> Result<(), Self::Error> {
        Ok(())
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    println!("Hello, world! test!!");
    let sensor = lidar::Sensor::new();
    println!("done!!");
    let mut port = tokio_serial::new(DEFAULT_TTY, DEFAULT_BAUD).open_native_async()?;
    port.set_exclusive(false)
        .expect("failed to set the port as non-exclusive");
    port.set_flow_control(tokio_serial::FlowControl::None)
        .expect("failed to set hardware control flow");
    port.set_data_bits(tokio_serial::DataBits::Eight)
        .expect("failed to set databits to 8");
    port.set_timeout(Duration::ZERO)
        .expect("failed to set the timeout to zero");
    _ = port.flush();

    let codec = LidarCodec { sensor };
    let mut reader = FramedRead::new(port, codec);
    // let mut reader = codec.framed(port);
    while let Some(scans) = reader.next().await {
        println!("RETURNED FROM SCAN READER WOWOWOWO");
        println!("scans: {:?}", scans);
    }
    Ok(())
}
