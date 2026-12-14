//! Compare the two little-endian GRID_PACKET_TRACE files by pose. A change
//! in one frame's packet count must not shift every later comparison.
use std::io::{self, BufReader, Read};

fn frame(input: &mut impl Read, words: &mut Vec<u8>) -> io::Result<Option<u32>> {
    let mut header = [0; 8];
    if input.read(&mut header[..1])? == 0 {
        return Ok(None);
    }
    input.read_exact(&mut header[1..])?;
    let tick = u32::from_le_bytes(header[..4].try_into().unwrap());
    let len = u32::from_le_bytes(header[4..].try_into().unwrap());
    // Same upper bound as the replay test's packet arena.
    if len > 65536 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("tick {tick} has {len} words"),
        ));
    }
    words.resize(len as usize * 4, 0);
    input.read_exact(words)?;
    Ok(Some(tick))
}

fn compare(mut before: impl Read, mut after: impl Read) -> io::Result<String> {
    let (mut a, mut b) = (Vec::new(), Vec::new());
    let (mut count, mut changed, mut total) = (0, 0, 0u64);
    let mut first = String::new();
    loop {
        let left = frame(&mut before, &mut a)?;
        let right = frame(&mut after, &mut b)?;
        if left != right {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Pose sequence diverged after {count} samples ({left:?} vs {right:?})"),
            ));
        }
        let Some(tick) = left else { break };
        count += 1;
        total += a.len() as u64 / 4;
        if a != b {
            changed += 1;
            if changed == 1 {
                let offset = a
                    .chunks_exact(4)
                    .zip(b.chunks_exact(4))
                    .take_while(|(x, y)| x == y)
                    .count();
                first = format!("First difference at tick {tick}, sample {count}, word offset {offset} ({} vs {} words)", a.len()/4,b.len()/4);
            }
        }
    }
    if count == 0 || changed != 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{changed} changed draws in {count} samples. {first}"),
        ));
    }
    Ok(format!("{count} identical draws, {total} GPU words"))
}

fn main() -> io::Result<()> {
    let mut paths = std::env::args_os().skip(1);
    let mut open =
        || std::fs::File::open(paths.next().expect("expected two trace files")).map(BufReader::new);
    println!("{}", compare(open()?, open()?)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn bytes(words: &[u32]) -> Vec<u8> {
        words.iter().flat_map(|w| w.to_le_bytes()).collect()
    }
    #[test]
    fn repeated_poses_realign_after_a_length_change() {
        let a = bytes(&[23, 0, 23, 1, 8, 24, 1, 5]);
        let b = bytes(&[23, 0, 23, 2, 8, 9, 24, 1, 5]);
        let err = compare(&a[..], &b[..]).unwrap_err().to_string();
        assert!(err.contains("1 changed draws in 3"));
        assert!(err.contains("tick 23, sample 2, word offset 1"));
        assert!(compare(&a[..], &a[..])
            .unwrap()
            .contains("3 identical draws, 2 GPU words"));
    }
    #[test]
    fn malformed_or_incomplete_pairs_fail() {
        let a = bytes(&[1, 1, 5]);
        for b in [
            &a[..2],
            &a[..10],
            &bytes(&[1, 65537]),
            &bytes(&[2, 1, 5]),
            &bytes(&[1, 1, 6]),
            &[],
        ] {
            assert!(compare(&a[..], b).is_err());
        }
        assert!(compare(&[][..], &[][..]).is_err());
    }
}
