use clap::Parser;
use serde::Deserialize;
use std::borrow::Cow;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// Log file with one JSON object per line.
    path: PathBuf,

    /// Maximum number of services to show.
    #[arg(long, default_value_t = 5)]
    top: usize,
}

#[derive(Deserialize)]
struct Record<'a> {
    #[serde(borrow)]
    level: Cow<'a, str>,
    #[serde(borrow)]
    service: Cow<'a, str>,
}

#[derive(Default)]
struct Summary {
    entries: u64,
    invalid: u64,
    errors: u64,
    errors_by_service: HashMap<String, u64>,
}

fn summarise(mut input: impl BufRead) -> io::Result<Summary> {
    let mut summary = Summary::default();
    let mut line = Vec::new();

    while input.read_until(b'\n', &mut line)? != 0 {
        let record = std::str::from_utf8(&line)
            .ok()
            .filter(|text| text.trim_start().starts_with('{'))
            .and_then(|text| serde_json::from_str::<Record<'_>>(text).ok())
            .filter(|record| !record.level.trim().is_empty() && !record.service.trim().is_empty());

        if let Some(record) = record {
            summary.entries += 1;
            if record.level.eq_ignore_ascii_case("error") {
                summary.errors += 1;
                match summary.errors_by_service.get_mut(record.service.as_ref()) {
                    Some(count) => *count += 1,
                    None => {
                        summary
                            .errors_by_service
                            .insert(record.service.into_owned(), 1);
                    }
                }
            }
        } else {
            summary.invalid += 1;
        }

        line.clear();
    }

    Ok(summary)
}

fn write_summary(summary: Summary, top: usize, mut out: impl Write) -> io::Result<()> {
    writeln!(out, "Valid entries: {}", summary.entries)?;
    writeln!(out, "Error entries: {}", summary.errors)?;
    writeln!(out, "Invalid lines: {}", summary.invalid)?;

    if top == 0 || summary.errors_by_service.is_empty() {
        return Ok(());
    }

    let mut services: Vec<_> = summary.errors_by_service.into_iter().collect();
    services.sort_unstable_by(|(left_name, left_count), (right_name, right_count)| {
        right_count
            .cmp(left_count)
            .then_with(|| left_name.cmp(right_name))
    });
    writeln!(out, "Top services by errors:")?;
    for (name, count) in services.into_iter().take(top) {
        writeln!(out, "  {count:>6}  {name:?}")?;
    }

    Ok(())
}

fn main() -> ExitCode {
    let args = Args::parse();
    let summary = match File::open(&args.path).and_then(|file| summarise(BufReader::new(file))) {
        Ok(summary) => summary,
        Err(error) => {
            eprintln!("log-summary: {}: {error}", args.path.display());
            return ExitCode::FAILURE;
        }
    };

    match write_summary(summary, args.top, io::stdout().lock()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("log-summary: could not write summary: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::summarise;

    #[test]
    fn skips_bad_records_and_keeps_reading() {
        let input = b"{\"level\":\"ERROR\",\"service\":\"api\"}\r\n\
                      [\"ERROR\",\"not-an-object\"]\n\
                      {\"level\":\"WARN\"}\n\
                      {\"level\":\"ERROR\",\"service\":\" \"}\n\
                      {\"level\":\"INFO\",\"service\":\"\xFF\"}\n\
                      \n\
                      {\"level\":\"Error\",\"service\":\"api\"}";
        let summary = summarise(&input[..]).unwrap();

        assert_eq!(summary.entries, 2);
        assert_eq!(summary.invalid, 5);
        assert_eq!(summary.errors, 2);
        assert_eq!(summary.errors_by_service.get("api"), Some(&2));
    }
}
