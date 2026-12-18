# Local changes

Source: `gpui-fast-windows` 0.1.23 from crates.io (longbridge/gpui-fast, Apache-2.0).

This copy carries two frame-scheduler fixes for a launcher freeze after its first frame:

- `src/fast/frame_schedule.rs`: `FrameRequest::request` always stores the request and wakes
  the VSync worker. Coalescing into an already-pending request lost the wakeup after the
  worker skipped a hidden window.
- `src/platform.rs`: the worker drops a hidden window's pending frame request, so it cannot
  stay latched and swallow the first frame after the window becomes presentable again.
- `Cargo.toml`: adds the `serde_json` dev-dependency the crate's unit tests use, which the
  published manifest omits.

Regression test: `pending_request_still_wakes_worker_on_next_request` in
`src/fast/frame_schedule.rs`.

From the repository root:

```sh
cargo test --manifest-path launcher/vendor/gpui-fast-windows/Cargo.toml --locked \
  --features test-support --lib fast::frame_schedule::tests
```
