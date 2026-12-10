//! Usage: coder-icons <app-icon.svg> <out-dir>
//! Writes favicon-16x16.png, favicon-32x32.png, apple-touch-icon.png (180), icon-192x192.png,
//! icon-512x512.png, favicon.ico (16/32/48) and app-icon.ico (16..256) into <out-dir>.

use resvg::{tiny_skia, usvg};
use std::{env, fs, path::Path, process::ExitCode};

fn render(tree: &usvg::Tree, size: u32) -> Result<tiny_skia::Pixmap, String> {
    let mut pixmap = tiny_skia::Pixmap::new(size, size).ok_or("zero-size pixmap")?;
    let scale = size as f32 / tree.size().width().max(tree.size().height());
    resvg::render(tree, tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
    Ok(pixmap)
}

fn write_ico(tree: &usvg::Tree, sizes: &[u32], out: &Path) -> Result<(), String> {
    let mut dir = ico::IconDir::new(ico::ResourceType::Icon);
    for &size in sizes {
        let pixmap = render(tree, size)?;
        // tiny-skia stores premultiplied RGBA; ICO wants straight alpha.
        let rgba: Vec<u8> = pixmap.pixels().iter().flat_map(|p| {
            let c = p.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        }).collect();
        let image = ico::IconImage::from_rgba_data(size, size, rgba);
        dir.add_entry(ico::IconDirEntry::encode(&image).map_err(|e| e.to_string())?);
    }
    let file = fs::File::create(out).map_err(|e| format!("{}: {e}", out.display()))?;
    dir.write(file).map_err(|e| e.to_string())
}

fn run(svg: &Path, out: &Path) -> Result<(), String> {
    let data = fs::read(svg).map_err(|e| format!("{}: {e}", svg.display()))?;
    let tree = usvg::Tree::from_data(&data, &usvg::Options::default()).map_err(|e| e.to_string())?;
    fs::create_dir_all(out).map_err(|e| e.to_string())?;
    for (name, size) in [
        ("favicon-16x16.png", 16),
        ("favicon-32x32.png", 32),
        ("apple-touch-icon.png", 180),
        ("icon-192x192.png", 192),
        ("icon-512x512.png", 512),
        ("app-icon-1024.png", 1024),
    ] {
        let path = out.join(name);
        render(&tree, size)?.save_png(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        println!("wrote {}", path.display());
    }
    write_ico(&tree, &[16, 32, 48], &out.join("favicon.ico"))?;
    write_ico(&tree, &[16, 24, 32, 48, 64, 128, 256], &out.join("app-icon.ico"))?;
    println!("wrote favicon.ico, app-icon.ico");
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        eprintln!("usage: coder-icons <app-icon.svg> <out-dir>");
        return ExitCode::from(2);
    }
    match run(Path::new(&args[1]), Path::new(&args[2])) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_opaque_center_and_clear_corner() {
        let svg = include_bytes!("../../../../assets/coder/app-icon.svg");
        let tree = usvg::Tree::from_data(svg, &usvg::Options::default()).unwrap();
        let p = render(&tree, 64).unwrap();
        assert_eq!(p.pixel(0, 0).unwrap().alpha(), 0, "corner outside the rounded square is transparent");
        assert_eq!(p.pixel(32, 32).unwrap().alpha(), 255, "center is opaque");
    }
}
