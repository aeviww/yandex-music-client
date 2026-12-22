use super::model::LrcLine;

fn parse_stamp(stamp: &str) -> Option<i64> {
    let (mm, rest) = stamp.split_once(':')?;
    let minutes: i64 = mm.trim().parse().ok()?;
    let seconds: f64 = rest.replace(',', ".").trim().parse().ok()?;
    if !(0.0..3600.0).contains(&seconds) {
        return None;
    }
    Some(minutes * 60_000 + (seconds * 1000.0).round() as i64)
}

pub(super) fn parse_lrc(raw: &str) -> Vec<LrcLine> {
    let mut out: Vec<LrcLine> = Vec::new();

    for line in raw.lines() {
        let mut rest = line.trim();
        let mut stamps: Vec<i64> = Vec::new();

        while rest.starts_with('[') {
            let Some(end) = rest.find(']') else { break };
            let stamp = &rest[1..end];
            let tail = rest[end + 1..].trim_start();
            match parse_stamp(stamp) {
                Some(ms) => {
                    stamps.push(ms);
                    rest = tail;
                }
                None => {
                    if stamps.is_empty() {
                        rest = "";
                    }
                    break;
                }
            }
        }

        if stamps.is_empty() {
            continue;
        }

        let body = rest.trim().to_string();
        for ms in stamps {
            out.push(LrcLine {
                time_ms: ms,
                text: body.clone(),
            });
        }
    }

    out.sort_by_key(|line| line.time_ms);
    out
}

pub(super) fn plain_lines(raw: &str) -> Vec<LrcLine> {
    raw.trim()
        .lines()
        .map(|line| LrcLine {
            time_ms: 0,
            text: line.trim().to_string(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timestamps_are_sorted_and_repeated() {
        let lines = parse_lrc("[ar:Artist]\n[00:04.20][00:01,25]Verse\n[00:02.00]");
        assert_eq!(
            lines.iter().map(|line| line.time_ms).collect::<Vec<_>>(),
            [1250, 2000, 4200]
        );
        assert_eq!(lines[0].text, lines[2].text);
        assert!(lines[1].text.is_empty());
    }
}
