# subtitle-extractor

Automatically detects and extracts all embedded subtitle tracks from video files.

## Requirements

- Rust 1.75+
- ffmpeg (with ffprobe)

## Build

```bash
cargo build --release
```

## Usage

```bash
subtitle_extractor <input>...
```

**Examples**

```bash
# Single file
subtitle_extractor movie.mkv

# Multiple files
subtitle_extractor movie1.mkv movie2.mp4 movie3.avi

# Glob
subtitle_extractor /path/to/videos/*.mkv
```

## Output

Subtitle files are saved in the same directory as the source video.

```
movie.mkv -> movie.sub0.srt
          -> movie.sub1.ass
```

## Supported Codecs

| Codec              | Extension |
|--------------------|-----------|
| subrip             | .srt      |
| ass / ssa          | .ass      |
| webvtt             | .vtt      |
| dvd_subtitle       | .sub      |
| hdmv_pgs_subtitle  | .sup      |
| mov_text           | .srt      |
| microdvd           | .sub      |
| ttml               | .ttml     |
| sami               | .smi      |
| others             | .srt      |
