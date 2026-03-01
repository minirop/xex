use byteorder::BigEndian;
use byteorder::ReadBytesExt;
use portex::FileReader;
use portex::PEHeaders;
use std::fs::File;
use std::io::Error;
use std::io::ErrorKind;
use std::io::Seek;
use std::io::SeekFrom;

pub struct XexFile {
    pub file: File,
    pub headers: PEHeaders,
}

impl XexFile {
    pub fn open(filename: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let mut file = File::open(filename)?;
        let magic = file.read_u32::<BigEndian>()?;
        if magic != 0x58455832 {
            return Err(Box::new(Error::new(
                ErrorKind::InvalidInput,
                "Provided file is not a XEX2 file.",
            )));
        }

        let kind = file.read_u32::<BigEndian>()?;
        if kind != 1 {
            return Err(Box::new(Error::new(
                ErrorKind::InvalidInput,
                format!("Provided file is not a XEX2 game file. Expected 0x01 got {kind:#02X}"),
            )));
        }

        file.seek(SeekFrom::Start(20))?;
        let xex_opt_header_count = file.read_u32::<BigEndian>()? as u64;
        let mut data_descriptor_header = 0;
        for _ in 0..xex_opt_header_count {
            let id = file.read_u32::<BigEndian>()?;
            let val = file.read_u32::<BigEndian>()?;

            if (id >> 8) == 0x102 {
                // base_address = val;
            } else if (id >> 8) == 0x03 {
                data_descriptor_header = val;
            }
        }

        file.seek(SeekFrom::Start(data_descriptor_header as u64))?;

        let mut zero_offsets = vec![];
        let ddh_size = file.read_u32::<BigEndian>()?;
        let _ = file.read_u32::<BigEndian>()?;
        let ddh_count = (ddh_size / 8) - 1;
        let mut real_position = 0;
        for _ in 0..ddh_count {
            let block_size = file.read_u32::<BigEndian>()?;
            let block_zero = file.read_u32::<BigEndian>()?;
            real_position += block_size;
            zero_offsets.push((real_position, block_zero));
            real_position += block_zero;
        }

        let reader = FileReader::open("default.xex")?;
        let mut headers = PEHeaders::read_from(&reader, 0x2000)?;

        for header in headers.section_headers.iter_mut() {
            let mut total_removed = 0;
            let virtual_address = header.virtual_address;
            for (virt, zero) in &zero_offsets {
                if virtual_address < *virt {
                    header.pointer_to_raw_data = 0x2000 + virtual_address - total_removed;
                    break;
                } else {
                    total_removed += zero;
                }
            }
        }

        Ok(Self { file, headers })
    }
}
