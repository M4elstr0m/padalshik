use std::cmp::Ordering;

pub fn compare(left: &str, right: &str) -> Ordering {
    let (left_epoch, left_version, left_release) = split(left);
    let (right_epoch, right_version, right_release) = split(right);
    segments(left_epoch, right_epoch)
        .then_with(|| segments(left_version, right_version))
        .then_with(|| match (left_release, right_release) {
            (Some(left), Some(right)) => segments(left, right),
            _ => Ordering::Equal,
        })
}

fn split(full: &str) -> (&str, &str, Option<&str>) {
    let (epoch, rest) = full.split_once(':').unwrap_or(("0", full));
    match rest.rsplit_once('-') {
        Some((version, release)) => (epoch, version, Some(release)),
        None => (epoch, rest, None),
    }
}

fn segments(left: &str, right: &str) -> Ordering {
    if left == right {
        return Ordering::Equal;
    }
    let (mut a, mut b) = (left.as_bytes(), right.as_bytes());
    while !a.is_empty() && !b.is_empty() {
        let a_gap = a.iter().take_while(|c| !c.is_ascii_alphanumeric()).count();
        let b_gap = b.iter().take_while(|c| !c.is_ascii_alphanumeric()).count();
        (a, b) = (&a[a_gap..], &b[b_gap..]);
        if a.is_empty() || b.is_empty() {
            break;
        }
        if a_gap != b_gap {
            return a_gap.cmp(&b_gap);
        }
        let numeric = a[0].is_ascii_digit();
        let kind: fn(&u8) -> bool = if numeric {
            u8::is_ascii_digit
        } else {
            u8::is_ascii_alphabetic
        };
        let a_len = a.iter().take_while(|c| kind(c)).count();
        let b_len = b.iter().take_while(|c| kind(c)).count();
        if b_len == 0 {
            return if numeric {
                Ordering::Greater
            } else {
                Ordering::Less
            };
        }
        let (mut x, mut y) = (&a[..a_len], &b[..b_len]);
        if numeric {
            x = &x[x.iter().take_while(|c| **c == b'0').count()..];
            y = &y[y.iter().take_while(|c| **c == b'0').count()..];
        }
        let by_length = if numeric {
            x.len().cmp(&y.len())
        } else {
            Ordering::Equal
        };
        let order = by_length.then_with(|| x.cmp(y));
        if order != Ordering::Equal {
            return order;
        }
        (a, b) = (&a[a_len..], &b[b_len..]);
    }
    match (a.first(), b.first()) {
        (None, None) => Ordering::Equal,
        (None, Some(next)) if !next.is_ascii_alphabetic() => Ordering::Less,
        (Some(next), _) if next.is_ascii_alphabetic() => Ordering::Less,
        _ => Ordering::Greater,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orders_like_pacman() {
        let ascending = [
            ("1.0a", "1.0"),
            ("1.0", "1.0.1"),
            ("1.9", "1.10"),
            ("2.0-1", "2.0-2"),
            ("9.9", "1:1.0"),
        ];
        for (older, newer) in ascending {
            assert_eq!(compare(older, newer), Ordering::Less, "{older} < {newer}");
        }
        assert_eq!(compare("1.001", "1.1"), Ordering::Equal);
        assert_eq!(compare("1.0-3", "1.0"), Ordering::Equal);
    }
}
