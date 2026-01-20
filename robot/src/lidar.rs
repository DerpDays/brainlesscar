use zerocopy::{FromBytes, Immutable, IntoBytes, Unaligned};

pub const PKG_HEADER: u8 = 0x54;
pub const PKG_VER_LEN: u8 = 0x2C;
pub const POINT_PER_PACK: usize = 12;

pub const CRC_TABLE: [u8; 256] = [
    0x00, 0x4d, 0x9a, 0xd7, 0x79, 0x34, 0xe3, 0xae, 0xf2, 0xbf, 0x68, 0x25, 0x8b, 0xc6, 0x11, 0x5c,
    0xa9, 0xe4, 0x33, 0x7e, 0xd0, 0x9d, 0x4a, 0x07, 0x5b, 0x16, 0xc1, 0x8c, 0x22, 0x6f, 0xb8, 0xf5,
    0x1f, 0x52, 0x85, 0xc8, 0x66, 0x2b, 0xfc, 0xb1, 0xed, 0xa0, 0x77, 0x3a, 0x94, 0xd9, 0x0e, 0x43,
    0xb6, 0xfb, 0x2c, 0x61, 0xcf, 0x82, 0x55, 0x18, 0x44, 0x09, 0xde, 0x93, 0x3d, 0x70, 0xa7, 0xea,
    0x3e, 0x73, 0xa4, 0xe9, 0x47, 0x0a, 0xdd, 0x90, 0xcc, 0x81, 0x56, 0x1b, 0xb5, 0xf8, 0x2f, 0x62,
    0x97, 0xda, 0x0d, 0x40, 0xee, 0xa3, 0x74, 0x39, 0x65, 0x28, 0xff, 0xb2, 0x1c, 0x51, 0x86, 0xcb,
    0x21, 0x6c, 0xbb, 0xf6, 0x58, 0x15, 0xc2, 0x8f, 0xd3, 0x9e, 0x49, 0x04, 0xaa, 0xe7, 0x30, 0x7d,
    0x88, 0xc5, 0x12, 0x5f, 0xf1, 0xbc, 0x6b, 0x26, 0x7a, 0x37, 0xe0, 0xad, 0x03, 0x4e, 0x99, 0xd4,
    0x7c, 0x31, 0xe6, 0xab, 0x05, 0x48, 0x9f, 0xd2, 0x8e, 0xc3, 0x14, 0x59, 0xf7, 0xba, 0x6d, 0x20,
    0xd5, 0x98, 0x4f, 0x02, 0xac, 0xe1, 0x36, 0x7b, 0x27, 0x6a, 0xbd, 0xf0, 0x5e, 0x13, 0xc4, 0x89,
    0x63, 0x2e, 0xf9, 0xb4, 0x1a, 0x57, 0x80, 0xcd, 0x91, 0xdc, 0x0b, 0x46, 0xe8, 0xa5, 0x72, 0x3f,
    0xca, 0x87, 0x50, 0x1d, 0xb3, 0xfe, 0x29, 0x64, 0x38, 0x75, 0xa2, 0xef, 0x41, 0x0c, 0xdb, 0x96,
    0x42, 0x0f, 0xd8, 0x95, 0x3b, 0x76, 0xa1, 0xec, 0xb0, 0xfd, 0x2a, 0x67, 0xc9, 0x84, 0x53, 0x1e,
    0xeb, 0xa6, 0x71, 0x3c, 0x92, 0xdf, 0x08, 0x45, 0x19, 0x54, 0x83, 0xce, 0x60, 0x2d, 0xfa, 0xb7,
    0x5d, 0x10, 0xc7, 0x8a, 0x24, 0x69, 0xbe, 0xf3, 0xaf, 0xe2, 0x35, 0x78, 0xd6, 0x9b, 0x4c, 0x01,
    0xf4, 0xb9, 0x6e, 0x23, 0x8d, 0xc0, 0x17, 0x5a, 0x06, 0x4b, 0x9c, 0xd1, 0x7f, 0x32, 0xe5, 0xa8,
];

#[repr(C, packed(1))]
#[derive(Copy, Clone, Debug, Unaligned, FromBytes, IntoBytes, Immutable)]
pub struct PackedPoint {
    pub distance: u16,
    pub confidence: u8,
}

#[repr(C, packed(1))]
#[derive(Copy, Clone, Debug, Unaligned, FromBytes, IntoBytes, Immutable)]
pub struct PackedFrame {
    pub header: u8,
    pub ver_len: u8,
    pub speed: u16,
    pub start_angle: u16,
    pub points: [PackedPoint; POINT_PER_PACK],
    pub end_angle: u16,
    pub timestamp: u16,
    pub crc8: u8,
}

#[derive(Copy, Clone, Debug, Default)]
pub struct Point {
    angle: f64,
    distance: u16,
    confidence: u8,
}

#[derive(Copy, Clone, Debug)]
pub struct PointPacket {
    start_angle: f64,
    end_angle: f64,
    points: [Point; 12],
}

#[derive(Clone, Debug)]
pub struct LidarScan {
    points: Vec<Point>,
}

pub struct Sensor {
    timestamp: u16,
    speed: f64,
    tmp_data: Vec<u8>,

    current_packets: Vec<PointPacket>,
    min_angle: f64,
    max_angle: f64,

    error_count: usize,
    // is_pkg_ready: bool,
    // is_frame_ready: bool,
    //
    //
    //
    // output: LaserScan,
    // 	uint16_t mTimestamp;
    // 	double mSpeed;
    // 	std::vector<uint8_t> mDataTmp;
    // 	long mErrorTimes;
    // 	std::array<PointData, POINT_PER_PACK>mOnePkg;
    // 	std::vector<PointData> mFrameTmp;
    // 	bool mIsPkgReady;
    // 	bool mFrameReady;
    // 	sensor_msgs::LaserScan output;
    // 	void ToLaserscan(std::vector<PointData> src);
}

impl Sensor {
    pub fn new() -> Self {
        Self {
            timestamp: 0,
            speed: 0.,
            tmp_data: vec![],

            current_packets: vec![],
            min_angle: 0.,
            max_angle: 0.,

            error_count: 0,
        }
    }
    pub fn parse_packets(&mut self, data: &[u8]) -> Option<Vec<LidarScan>> {
        self.tmp_data.extend_from_slice(data);
        // if we have less than a single frame of data, we wait until we receive more data before
        // parsing.
        if self.tmp_data.len() < size_of::<PackedFrame>() {
            return None;
        }
        // FIXME: we could probably just drop earlier frames if we have more than 100 in the queue,
        // left like this to stay faithful to the official SDK implementation.
        //
        // if the amount of frames we have is more than 100, it means there is an
        if self.tmp_data.len() > size_of::<PackedFrame>() * 100 {
            println!("nuking data because there was an error!");
            self.tmp_data.clear();
            self.error_count += 1;
            return None;
        }

        let mut scans = vec![];

        while self.tmp_data.len() >= size_of::<PackedFrame>() {
            let Some(packet_start) = self.tmp_data.chunks_exact(2).position(|x| {
                x[0] == PKG_HEADER && ((x[1] == PKG_VER_LEN) || x[1] == (PKG_VER_LEN | (0x07 << 5)))
            }) else {
                return None;
            };
            // convert the chunk position into byte position
            let packet_start = packet_start * 2;

            println!(
                "packet start is at: {packet_start}, len is {}",
                self.tmp_data.len()
            );

            if self.tmp_data.len() - packet_start < size_of::<PackedFrame>() {
                println!("draining");
                self.error_count += 1;
                self.tmp_data.drain(..packet_start);
                continue;
            }
            // FIXME: after we get a crc error everything dies.
            let (frame, crc) = {
                let frame_data = self.tmp_data.drain(..size_of::<PackedFrame>());
                let frame_raw = frame_data.as_slice();
                let frame = PackedFrame::read_from_bytes(frame_raw).unwrap();
                let crc = frame_raw
                    .iter()
                    .take(frame_raw.len() - 1)
                    .fold(0, |acc, &b| CRC_TABLE[(acc ^ b) as usize]);
                (frame, crc)
            };
            if crc != frame.crc8 {
                self.error_count += 1;
                println!("got error in crc");
                continue;
            }

            let diff: f64 =
                (frame.end_angle as f64 / 100. - frame.start_angle as f64 / 100. + 360.) % 360.;
            let threshold = (((frame.speed as f64 * POINT_PER_PACK as f64) / 2300.) * 3.) / 2.;
            if diff > threshold {
                self.error_count += 1;
            } else {
                self.speed = frame.speed as f64;
                self.timestamp = frame.timestamp;
                let diff = ((frame.end_angle as u32 + 36000)
                    .saturating_sub(frame.start_angle as u32))
                    % 36000;
                let step = (diff as f64 / (POINT_PER_PACK - 1) as f64 / 100.) as f64;
                let start = frame.start_angle as f64 / 100.;
                let end = (frame.end_angle % 36000) as f64 / 100.;

                let mut data: [Point; POINT_PER_PACK] = Default::default();
                for i in 0..POINT_PER_PACK {
                    data[i] = Point {
                        angle: (start + (i as f64) * step) % 360.,
                        distance: frame.points[i].distance,
                        confidence: frame.points[i].confidence,
                    };
                }

                if self.min_angle > start {
                    self.min_angle = start;
                }
                if self.max_angle < end {
                    self.max_angle = end;
                }
                self.current_packets.push(PointPacket {
                    start_angle: start,
                    end_angle: end,
                    points: data,
                });

                if self.max_angle - self.min_angle > 350. {
                    scans.push(LidarScan {
                        points: self
                            .current_packets
                            .drain(..)
                            .flat_map(|x| x.points.into_iter())
                            .collect(),
                    });
                    self.min_angle = 0.;
                    self.max_angle = 0.;
                }

                // todo: single package stuff - mOnePkg.back().angle = end;
            }

            if self.tmp_data.len() < size_of::<PackedFrame>() {
                break;
            }
        }

        Some(scans)
    }
}

// struct LaserScan {
//     angle_min: f32,
//     angle_max: f32,
//     angle_increment: f32,
//     time_increment: f32,
//     scan_time: f32,
//     range_min: f32,
//     range_max: f32,
//     //
//     // Have size:
//     // unsigned int beam_size = ceil((angle_max - angle_min) / angle_increment);
//     //
//     ranges: Vec<f32>,
//     intensities: Vec<f32>,
// }
//
// impl LaserScan {
//     pub fn tag_points(&self, points: &[PackedPoint]) -> Vec<Point> {
//         todo!()
//     }
// }

//
// class LiPkg
// {
// public:
// 	LiPkg();
// 	double GetSpeed(void);	/*Lidar spin speed (Hz)*/
// 	uint16_t GetTimestamp(void) { return mTimestamp; }   /*time stamp of the packet */
// 	bool IsPkgReady(void) { return mIsPkgReady; }/*a packet is ready */
// 	bool IsFrameReady(void) { return mFrameReady; }/*Lidar data frame is ready*/
// 	void ResetFrameReady(void) { mFrameReady=false; }
// 	long GetErrorTimes(void) { return mErrorTimes; }/*the number of errors in parser process of lidar data frame*/
// 	const std::array<PointData, POINT_PER_PACK>& GetPkgData(void);/*original data package*/
// 	bool Parse(const uint8_t* data , long len);/*parse single packet*/
// 	bool AssemblePacket();/*combine stantard data into data frames and calibrate*/
// 	sensor_msgs::LaserScan GetLaserScan() {return output;}
//
// private:
// 	uint16_t mTimestamp;
// 	double mSpeed;
// 	std::vector<uint8_t> mDataTmp;
// 	long mErrorTimes;
// 	std::array<PointData, POINT_PER_PACK>mOnePkg;
// 	std::vector<PointData> mFrameTmp;
// 	bool mIsPkgReady;
// 	bool mFrameReady;
// 	sensor_msgs::LaserScan output;
// 	void ToLaserscan(std::vector<PointData> src);
// };
// #endif
