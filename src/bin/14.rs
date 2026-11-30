advent_of_code::solution!(14);

const HEX: &[u8; 16] = b"0123456789abcdef";

fn to_hex(digest: &[u8; 16], out: &mut [u8; 32]) {
    for (i, &b) in digest.iter().enumerate() {
        out[2 * i] = HEX[(b >> 4) as usize];
        out[2 * i + 1] = HEX[(b & 0x0f) as usize];
    }
}

// scan keeps track of the first triple and which chars (0-f) had a run of 5 in a bitmask
fn scan(digest: &[u8; 16]) -> (Option<u8>, u16) {
    // split each byte into two nibbles - the 16byte digest is 32 ascii chars
    let mut nibbles = [0u8; 32];
    for (i, &b) in digest.iter().enumerate() {
        nibbles[2 * i] = b >> 4; // high nibble is first hex char
        nibbles[2 * i + 1] = b & 0x0f; // low nibble is 2nd
    }

    let mut triple = None;
    let mut quints = 0u16;
    let mut run = 1;
    for i in 1..32 {
        run = if nibbles[i] == nibbles[i - 1] {
            run + 1
        } else {
            1
        };
        if run == 3 && triple.is_none() {
            triple = Some(nibbles[i]);
        }
        if run == 5 {
            quints |= 1 << nibbles[i];
        }
    }
    (triple, quints)
}

pub fn part_one(input: &str) -> Option<u64> {
    // ugh, more MD5 crap... refer back to day 5
    let salt = input.trim();
    let mut buf = Vec::with_capacity(salt.len() + 20); // we'll never need 20 bytes for the curr
    let mut itoa_buf = itoa::Buffer::new();

    let mut cache: Vec<(Option<u8>, u16)> = Vec::new();
    let mut found = 0;

    // idx, triplet
    // idx, quint
    for i in 0.. {
        // make sure we've hashed up to i + 1000
        while cache.len() <= i + 1000 {
            buf.clear();
            buf.extend_from_slice(salt.as_bytes());
            buf.extend_from_slice(itoa_buf.format(cache.len()).as_bytes());

            let digest = fast_md5::digest(&buf);
            cache.push(scan(&digest));
        }

        if let (Some(c), _) = cache[i] {
            let has_quint = cache[i + 1..=i + 1000]
                .iter()
                .any(|&(_, quints)| quints & (1 << c) != 0);
            if has_quint {
                found += 1;
                if found == 64 {
                    return Some(i as u64);
                }
            }
        }
    }
    unreachable!()
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(22728));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
