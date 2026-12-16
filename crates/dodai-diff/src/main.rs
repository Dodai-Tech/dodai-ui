//! `dodai-diff A B [--tolerance N] [--out DIFF.png]` compares two PNGs; with two directories it
//! compares the files they share by name and prints a table (JSON lines with `--json`).
//! `--max-blocks P` makes the exit code 1 when any pair differs by more than P percent of cells
//! or has the wrong size; files in only one directory are listed and fail too.

use dodai_diff::{compare, Options, Picture, Report};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn pngs(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.ends_with(".png"))
        .collect();
    v.sort();
    v
}

fn run(a: &Path, b: &Path, opt: Options, out: Option<&Path>) -> Result<Report, dodai_diff::Error> {
    let (r, img) = compare(&Picture::open(a)?, &Picture::open(b)?, opt);
    if let Some(o) = out {
        img.save(o)?;
    }
    Ok(r)
}

/// A manifest cell: component origin and available cell extent, all in window points.
#[derive(Debug)]
struct Cell<'a> {
    name: &'a str,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

fn cells(text: &str) -> Result<Vec<Cell<'_>>, &'static str> {
    let mut result = Vec::new();
    for line in text.lines().filter(|l| !l.starts_with("window\t")) {
        let fields: Vec<_> = line.split('\t').collect();
        let [name, x, y, w, h] = fields.as_slice() else {
            return Err("expected name, x, y, width and height in every cell");
        };
        let parse = |s: &str| s.parse::<f32>().ok().filter(|n| n.is_finite() && *n >= 0.0);
        let (Some(x), Some(y), Some(w), Some(h)) = (parse(x), parse(y), parse(w), parse(h)) else {
            return Err("invalid cell coordinates or dimensions");
        };
        if name.is_empty() || w == 0.0 || h == 0.0 {
            return Err("empty cell name or dimensions");
        }
        result.push(Cell { name, x, y, w, h });
    }
    if result.is_empty() {
        return Err("manifest has no cells");
    }
    Ok(result)
}

/// Count non-background pixels beyond the design's right or bottom edge, within the cell.
fn overflow(cell: &Picture, design: (usize, usize), bg: [u8; 3], tolerance: u8) -> (usize, bool) {
    let mut count = 0;
    let mut touches_edge = false;
    for y in 0..cell.height {
        for x in 0..cell.width {
            if (x >= design.0 || y >= design.1)
                && cell.rgb[y * cell.width + x]
                    .iter()
                    .zip(bg)
                    .any(|(a, b)| a.abs_diff(b) > tolerance)
            {
                count += 1;
                touches_edge |= x + 1 == cell.width || y + 1 == cell.height;
            }
        }
    }
    (count, touches_edge)
}

/// `dodai-diff grid SHOT MANIFEST DESIGN_DIR --scale S --top T [--out DIR] [--max-blocks P]`:
/// the manifest has `window W H`, then `name X Y W H` in points (tab separated). The score uses
/// the design-sized crop; non-background pixels beyond it are reported separately within the cell.
fn grid(rest: &[String]) -> ExitCode {
    let (mut pos, mut scale, mut top, mut out, mut max, mut fail_overflow) = (
        Vec::new(),
        1.0f32,
        0.0f32,
        None::<PathBuf>,
        None::<f32>,
        false,
    );
    let mut it = rest.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--scale" => scale = it.next().and_then(|v| v.parse().ok()).unwrap_or(scale),
            "--top" => top = it.next().and_then(|v| v.parse().ok()).unwrap_or(top),
            "--out" => out = it.next().map(PathBuf::from),
            "--max-blocks" => max = it.next().and_then(|v| v.parse().ok()),
            "--fail-overflow" => fail_overflow = true,
            _ => pos.push(a.clone()),
        }
    }
    let [shot, manifest, dir] = pos.as_slice() else {
        eprintln!("usage: dodai-diff grid SHOT MANIFEST DESIGN_DIR --scale S --top T [--out DIR] [--max-blocks P] [--fail-overflow]");
        return ExitCode::from(2);
    };
    let shot = match Picture::open(Path::new(shot)) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    if let Some(o) = &out {
        let _ = std::fs::create_dir_all(o);
    }
    let text = std::fs::read_to_string(manifest).unwrap_or_default();
    let entries = match cells(&text) {
        Ok(entries) if scale.is_finite() && scale > 0.0 && top.is_finite() => entries,
        Ok(_) => {
            eprintln!("invalid scale or top");
            return ExitCode::from(2);
        }
        Err(e) => {
            eprintln!("invalid manifest: {e}");
            return ExitCode::from(2);
        }
    };
    let mut failed = false;
    for Cell { name, x, y, w, h } in entries {
        let file = name.replace(['/', ' '], "_");
        let (left, top_px) = ((x * scale) as usize, ((y + top) * scale) as usize);
        let (right, bottom) = (((x + w) * scale) as usize, ((y + h + top) * scale) as usize);
        if y + top < 0.0
            || right > shot.width
            || bottom > shot.height
            || right <= left
            || bottom <= top_px
        {
            eprintln!("cell outside screenshot: {name}");
            failed = true;
            continue;
        }
        // The bottom-right of the cell is normally clear, away from the component and its glow.
        let cell = shot.crop(left, top_px, right - left, bottom - top_px);
        let bg = cell
            .at(cell.width - 1, cell.height - 1)
            .unwrap_or([255, 255, 255]);
        let design = match Picture::open_on(&Path::new(dir).join(format!("{file}.png")), bg) {
            Ok(p) => p,
            Err(_) => {
                println!("   no design export: {name}");
                failed = true;
                continue;
            }
        };
        if design.width > cell.width || design.height > cell.height {
            eprintln!("design exceeds cell: {name}");
            failed = true;
            continue;
        }
        let mine = cell.crop(0, 0, design.width, design.height);
        let (outside, touches_edge) = overflow(&cell, (design.width, design.height), bg, 6);
        let (r, img) = compare(&mine, &design, Options::default());
        if let Some(o) = &out {
            let _ = img.save(&o.join(format!("{file}.png")));
        }
        let fmt = |b: Option<(usize, usize, usize, usize)>| {
            b.map_or("empty".into(), |(x, y, w, h)| format!("{w}x{h}@{x},{y}"))
        };
        let edge_note = if touches_edge {
            " (cell edge; may be clipped)"
        } else {
            ""
        };
        println!(
            "{:>6.2}% px {:>6.2}% blocks  {name}  gpui {}  design {}  middle {} / {}  bg {}  outside {outside} px{edge_note}",
            r.pixels,
            r.blocks,
            fmt(cell.content(bg, 6)),
            fmt(design.content(bg, 6)),
            hex(mine.at(mine.width / 2, mine.height / 2)),
            hex(design.at(design.width / 2, design.height / 2)),
            hex(Some(bg)),
        );
        failed |= max.is_some_and(|m| r.blocks > m) || (fail_overflow && outside > 0);
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn hex(c: Option<[u8; 3]>) -> String {
    c.map_or("-".into(), |[r, g, b]| format!("#{r:02x}{g:02x}{b:02x}"))
}

/// `dodai-diff size FILE` prints `W H` in pixels.
fn size(rest: &[String]) -> ExitCode {
    match rest.first().map(|p| Picture::open(Path::new(p))) {
        Some(Ok(p)) => {
            println!("{} {}", p.width, p.height);
            ExitCode::SUCCESS
        }
        Some(Err(e)) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
        None => {
            eprintln!("usage: dodai-diff size FILE");
            ExitCode::from(2)
        }
    }
}

/// Magenta, loosely: the display's colour profile shifts what the screenshot holds.
fn is_probe(p: Option<[u8; 3]>) -> bool {
    p.is_some_and(|[r, g, b]| r > 200 && b > 200 && g < 130)
}

/// `dodai-diff probe SHOT MANIFEST --scale S --top T`: the screenshot was taken with
/// `DODAI_PROBE=1`, so each cell holds a 16pt magenta square at its origin. Checks that every
/// square sits exactly where the manifest says (so the crop offsets of `grid` are right).
fn probe(rest: &[String]) -> ExitCode {
    let (mut pos, mut scale, mut top) = (Vec::new(), 1.0f32, 0.0f32);
    let mut it = rest.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--scale" => scale = it.next().and_then(|v| v.parse().ok()).unwrap_or(scale),
            "--top" => top = it.next().and_then(|v| v.parse().ok()).unwrap_or(top),
            _ => pos.push(a.clone()),
        }
    }
    let [shot, manifest] = pos.as_slice() else {
        eprintln!("usage: dodai-diff probe SHOT MANIFEST --scale S --top T");
        return ExitCode::from(2);
    };
    let Ok(shot) = Picture::open(Path::new(shot)) else {
        eprintln!("cannot read {shot}");
        return ExitCode::from(2);
    };
    let text = std::fs::read_to_string(manifest).unwrap_or_default();
    let entries = match cells(&text) {
        Ok(entries) if scale.is_finite() && scale > 0.0 && top.is_finite() => entries,
        Ok(_) => {
            eprintln!("invalid scale or top");
            return ExitCode::from(2);
        }
        Err(e) => {
            eprintln!("invalid manifest: {e}");
            return ExitCode::from(2);
        }
    };
    let side = (16.0 * scale) as usize;
    if side == 0 {
        eprintln!("scale too small for probe");
        return ExitCode::from(2);
    }
    let (mut bad, mut n) = (0, 0);
    for Cell { name, x, y, .. } in entries {
        let (px, py) = ((x * scale) as usize, ((y + top) * scale) as usize);
        let inside = is_probe(shot.at(px, py)) && is_probe(shot.at(px + side - 1, py + side - 1));
        let outside = !is_probe(shot.at(px.wrapping_sub(2), py))
            && !is_probe(shot.at(px, py.wrapping_sub(2)))
            && !is_probe(shot.at(px + side + 1, py + side + 1));
        n += 1;
        if !(inside && outside) {
            bad += 1;
            println!("probe off: {name} at {x},{y}");
        }
    }
    let first = (0..shot.height)
        .flat_map(|y| (0..shot.width).map(move |x| (x, y)))
        .find(|&(x, y)| is_probe(shot.at(x, y)));
    if let Some((x, y)) = first {
        println!("first square at pixel {x},{y}");
    }
    println!("probe: {} of {n} squares in place", n - bad);
    if bad > 0 || n == 0 {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn main() -> ExitCode {
    let all: Vec<String> = std::env::args().skip(1).collect();
    match all.first().map(String::as_str) {
        Some("size") => return size(&all[1..]),
        Some("probe") => return probe(&all[1..]),
        _ => {}
    }
    if all.first().map(String::as_str) == Some("grid") {
        return grid(&all[1..]);
    }
    let mut args = std::env::args().skip(1);
    let (mut pos, mut opt, mut out, mut json, mut max) = (
        Vec::<PathBuf>::new(),
        Options::default(),
        None,
        false,
        None::<f32>,
    );
    while let Some(a) = args.next() {
        match a.as_str() {
            "--tolerance" => {
                opt.tolerance = args
                    .next()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(opt.tolerance)
            }
            "--out" => out = args.next().map(PathBuf::from),
            "--max-blocks" => max = args.next().and_then(|v| v.parse().ok()),
            "--json" => json = true,
            _ => pos.push(PathBuf::from(a)),
        }
    }
    let [a, b] = pos.as_slice() else {
        eprintln!("usage: dodai-diff A B [--tolerance N] [--out DIFF] [--max-blocks P] [--json]");
        return ExitCode::from(2);
    };
    let mut failed = false;
    let show = |name: &str, r: &Report| -> bool {
        if json {
            println!("{}", r.json(name));
        } else {
            let size = if r.same_size() {
                String::new()
            } else {
                format!("  size {:?} vs {:?}", r.a, r.b)
            };
            println!(
                "{:>6.2}% px {:>6.2}% blocks  {name}{size}",
                r.pixels, r.blocks
            );
        }
        max.is_some_and(|m| r.blocks > m || !r.same_size())
    };
    if a.is_dir() && b.is_dir() {
        if let Some(o) = &out {
            let _ = std::fs::create_dir_all(o);
        }
        let (la, lb) = (pngs(a), pngs(b));
        for n in &la {
            if !lb.contains(n) {
                println!("   only in {}: {n}", a.display());
                failed = true;
                continue;
            }
            match run(
                &a.join(n),
                &b.join(n),
                opt,
                out.as_ref().map(|o| o.join(n)).as_deref(),
            ) {
                Ok(r) => failed |= show(n, &r),
                Err(e) => {
                    eprintln!("{e}");
                    failed = true;
                }
            }
        }
        for n in lb.iter().filter(|n| !la.contains(n)) {
            println!("   only in {}: {n}", b.display());
            failed = true;
        }
    } else {
        match run(a, b, opt, out.as_deref()) {
            Ok(r) => failed |= show(&a.display().to_string(), &r),
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::from(2);
            }
        }
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_requires_finite_positive_cell_sizes() {
        let parsed = cells("window\t100\t100\nTag\t1.5\t2\t20\t30\n").unwrap();
        assert_eq!(
            (parsed[0].name, parsed[0].x, parsed[0].w),
            ("Tag", 1.5, 20.0)
        );
        for bad in [
            "",
            "window\t1\t1",
            "Tag\t1\t2",
            "Tag\tNaN\t2\t1\t1",
            "Tag\t0\t0\t0\t1",
        ] {
            assert!(cells(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn outside_pixels_are_not_hidden_by_design_sized_crop() {
        let mut cell = Picture::solid(8, 8, [255; 3]);
        cell.rgb[2 * 8 + 5] = [0; 3];
        assert_eq!(overflow(&cell, (4, 4), [255; 3], 6), (1, false));
        cell.rgb[7 * 8 + 3] = [0; 3];
        assert_eq!(overflow(&cell, (4, 4), [255; 3], 6), (2, true));
        assert_eq!(overflow(&cell, (8, 8), [255; 3], 6), (0, false));
        cell.rgb[2 * 8 + 5] = [250; 3];
        cell.rgb[7 * 8 + 3] = [255; 3];
        assert_eq!(overflow(&cell, (4, 4), [255; 3], 6), (0, false));
    }

    #[test]
    fn grid_can_fail_on_overflow_and_reject_truncated_capture() {
        let dir = std::env::temp_dir().join(format!("dodai-grid-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let shot = dir.join("shot.png");
        let manifest = dir.join("manifest.tsv");
        let mut image = Picture::solid(8, 8, [255; 3]);
        image.rgb[2 * 8 + 5] = [0; 3];
        image.save(&shot).unwrap();
        Picture::solid(4, 4, [255; 3])
            .save(&dir.join("Tag.png"))
            .unwrap();
        std::fs::write(&manifest, "window\t8\t8\nTag\t0\t0\t8\t8\n").unwrap();
        let mut args = vec![
            shot.display().to_string(),
            manifest.display().to_string(),
            dir.display().to_string(),
        ];
        assert_eq!(grid(&args), ExitCode::SUCCESS);
        args.push("--fail-overflow".into());
        assert_eq!(grid(&args), ExitCode::FAILURE);
        std::fs::write(&manifest, "window\t8\t8\nTag\t0\t0\t9\t8\n").unwrap();
        assert_eq!(grid(&args), ExitCode::FAILURE);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
