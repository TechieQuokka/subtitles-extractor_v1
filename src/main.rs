use anyhow::{Context, Result};
use clap::Parser;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Parser, Debug)]
#[command(name = "subtitle_extractor")]
#[command(about = "Extract all embedded subtitles from video files")]
#[command(long_about = "
Accepts multiple video file paths and automatically detects and extracts
all embedded subtitle tracks from each file.
Subtitle files are saved in the same directory as the source video,
with a track number tag appended to the filename.
Example: /path/to/movie.mkv -> /path/to/movie.sub0.srt, /path/to/movie.sub1.ass
")]
struct Args {
    /// Input video file paths (one or more)
    #[arg(required = true)]
    inputs: Vec<PathBuf>,
}

#[derive(Debug)]
struct SubtitleStream {
    global_index: usize,
    sub_index: usize,
    codec: String,
    language: Option<String>,
    title: Option<String>,
}

/// Maps ffmpeg codec name to the appropriate file extension.
fn codec_to_ext(codec: &str) -> &str {
    match codec {
        "subrip"            => "srt",
        "ass" | "ssa"       => "ass",
        "webvtt"            => "vtt",
        "dvd_subtitle"      => "sub",
        "hdmv_pgs_subtitle" => "sup",
        "mov_text"          => "srt",
        "microdvd"          => "sub",
        "text"              => "txt",
        "ttml"              => "ttml",
        "sami"              => "smi",
        _                   => "srt",
    }
}

/// Uses ffprobe to list all subtitle streams in the given video file.
fn probe_subtitle_streams(input: &Path) -> Result<Vec<SubtitleStream>> {
    let output = Command::new("ffprobe")
        .args([
            "-v", "error",
            "-show_entries",
            "stream=index,codec_name:stream_tags=language,title",
            "-select_streams", "s",
            "-of", "csv=p=0",
            input.to_str().context("Failed to convert path to str")?,
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .context("Failed to run ffprobe. Make sure ffmpeg is installed.")?;

    if !output.status.success() {
        anyhow::bail!("ffprobe could not read file: {}", input.display());
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut streams = Vec::new();

    for (sub_index, line) in stdout.lines().enumerate() {
        // CSV columns: index, codec_name, language, title
        let fields: Vec<&str> = line.splitn(4, ',').collect();
        if fields.is_empty() || fields[0].trim().is_empty() {
            continue;
        }

        let global_index: usize = fields[0].trim().parse().unwrap_or(sub_index);
        let codec = fields.get(1).unwrap_or(&"unknown").trim().to_string();
        let language = fields.get(2)
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string());
        let title = fields.get(3)
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string());

        streams.push(SubtitleStream {
            global_index,
            sub_index,
            codec,
            language,
            title,
        });
    }

    Ok(streams)
}

/// Extracts a single subtitle stream and saves it next to the source video.
fn extract_one(input: &Path, stream: &SubtitleStream) -> Result<PathBuf> {
    let stem = input.file_stem().unwrap_or_default().to_string_lossy();
    let ext = codec_to_ext(&stream.codec);
    let output_path = input
        .parent()
        .unwrap_or(Path::new("."))
        .join(format!("{}.sub{}.{}", stem, stream.sub_index, ext));

    let map_spec = format!("0:{}", stream.global_index);

    let status = Command::new("ffmpeg")
        .args([
            "-y",
            "-i", input.to_str().context("Failed to convert path to str")?,
            "-map", &map_spec,
            output_path.to_str().context("Failed to convert output path to str")?,
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .context("Failed to run ffmpeg")?;

    if !status.success() {
        anyhow::bail!(
            "Failed to extract track #{} (codec: {})",
            stream.sub_index, stream.codec
        );
    }

    Ok(output_path)
}

/// Processes a single video file: probes streams and extracts all subtitles.
fn process_video(input: &Path) -> Result<()> {
    println!("Processing: {}", input.display());

    if !input.exists() {
        anyhow::bail!("File not found: {}", input.display());
    }

    let streams = probe_subtitle_streams(input)?;

    if streams.is_empty() {
        println!("  [skip] No embedded subtitles found.");
        return Ok(());
    }

    println!("  Found {} subtitle track(s).", streams.len());

    let mut success = 0;
    let mut fail = 0;

    for stream in &streams {
        let lang_info = match (&stream.language, &stream.title) {
            (Some(lang), Some(title)) => format!(" [lang={}, title={}]", lang, title),
            (Some(lang), None)        => format!(" [lang={}]", lang),
            (None, Some(title))       => format!(" [title={}]", title),
            (None, None)              => String::new(),
        };

        print!(
            "  sub{} (codec: {}){}  ->  ",
            stream.sub_index, stream.codec, lang_info
        );

        match extract_one(input, stream) {
            Ok(out) => {
                println!("OK: {}", out.file_name().unwrap_or_default().to_string_lossy());
                success += 1;
            }
            Err(e) => {
                println!("FAIL: {}", e);
                fail += 1;
            }
        }
    }

    println!("  Done: {} succeeded, {} failed.", success, fail);

    Ok(())
}

fn main() {
    let args = Args::parse();

    println!("subtitle_extractor");
    println!("Target files: {}", args.inputs.len());

    let mut total_ok = 0;
    let mut total_fail = 0;

    for input in &args.inputs {
        println!();
        match process_video(input) {
            Ok(()) => total_ok += 1,
            Err(e) => {
                eprintln!("  ERROR: {}", e);
                total_fail += 1;
            }
        }
    }

    println!();
    println!("----------------------------------------");
    println!("Finished: {} succeeded, {} failed.", total_ok, total_fail);
}
