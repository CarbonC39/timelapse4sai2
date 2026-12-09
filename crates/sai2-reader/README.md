# sai2-reader

Read composited canvases from a running 64-bit PaintTool SAI 2 process on
Windows or under Wine on Linux. The reader supports the 2026-07-02b Technical
Preview and the 2026-10-19 Major Renovated build, along with compatible
Renovated builds whose signatures and runtime layout can be validated.

Add the crate as a path dependency in your project's `Cargo.toml`.

```toml
[dependencies]
sai2-reader = { path = "../timelapse4sai2/crates/sai2-reader" }
```

Open a drawing in SAI 2, then discover the process and read its canvases.

```rust
use sai2_reader::Connection;

fn main() -> Result<(), String> {
    let connection = Connection::discover(None)?;
    let reader = connection.reader();
    for canvas in connection.canvases() {
        let rgb = reader.composite(canvas, false)?;
        println!("{}: {}×{}, {} RGB bytes",
            canvas.name, canvas.width, canvas.height, rgb.len());
    }
    Ok(())
}
```

Pass `Some(pid)` when more than one instance is running. `Connection::discover_detailed`
distinguishes discovery, process-access and compatibility errors. The resulting
`Reader` also exposes tile-level reads, and accepts a custom `ProcessMemory`
backend. `composite(canvas, false)` reads SAI's native BGRX tiles into a tightly
packed RGB buffer. Refresh the canvas list and retry if the canvas changes
during the read. The crate reads live process memory and does not parse
`.sai2` files on disk.
