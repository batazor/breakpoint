//! Подсказки при сборке с фичами `profiling-*` (Tracy / Chrome JSON).

pub fn print_startup() {
    #[cfg(any(feature = "profiling-tracy", feature = "profiling-chrome"))]
    {
        eprintln!("── breakpoint_2d: profiling build ──");
        #[cfg(feature = "profiling-chrome")]
        {
            match std::env::var("TRACE_CHROME") {
                Ok(path) => eprintln!(
                    "Chrome trace → {path} (ui.perfetto.dev; scripts/chrome_trace_top.py)"
                ),
                Err(_) => eprintln!(
                    "Set TRACE_CHROME=/abs/path/trace.json so the JSON is written to a known file."
                ),
            }
        }
        #[cfg(feature = "profiling-tracy")]
        eprintln!(
            "Tracy: connect the GUI or capture CLI; see https://bevy.org/learn/book/releasing-projects/profiling/"
        );
        eprintln!("Optional: RUST_LOG=info,wgpu=info for GPU spans (noisier).");
        eprintln!("Chrome trace flushes when the app exits cleanly.");
        eprintln!("Bevy Remote (world state, not traces): HTTP JSON-RPC on port 15702.");
    }
}
