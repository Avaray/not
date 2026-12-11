use std::io::Cursor;
use std::path::Path;

pub fn encode_wav_16(samples: &[[f32; 2]], sample_rate: u32) -> Vec<u8> {
    let spec = hound::WavSpec { channels: 2, sample_rate, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
    let mut cursor = Cursor::new(Vec::new());
    {
        let mut writer = hound::WavWriter::new(&mut cursor, spec).expect("wav writer over memory never fails");
        for frame in samples {
            writer.write_sample((frame[0].clamp(-1.0, 1.0) * i16::MAX as f32) as i16).expect("wav write over memory never fails");
            writer.write_sample((frame[1].clamp(-1.0, 1.0) * i16::MAX as f32) as i16).expect("wav write over memory never fails");
        }
        writer.finalize().expect("wav finalize over memory never fails");
    }
    cursor.into_inner()
}

pub fn write_wav_16(path: &Path, samples: &[[f32; 2]], sample_rate: u32) -> Result<(), hound::Error> {
    let spec = hound::WavSpec { channels: 2, sample_rate, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
    let mut writer = hound::WavWriter::create(path, spec)?;
    for frame in samples {
        writer.write_sample((frame[0].clamp(-1.0, 1.0) * i16::MAX as f32) as i16)?;
        writer.write_sample((frame[1].clamp(-1.0, 1.0) * i16::MAX as f32) as i16)?;
    }
    writer.finalize()?;
    Ok(())
}
