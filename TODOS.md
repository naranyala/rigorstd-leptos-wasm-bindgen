# Project Todo List

## Immediate Improvements
- Implement ResizeObserverHandle in the observer module.
- Add more comprehensive error types instead of using String for Result errors.
- Implement a more flexible Notification options system using a dedicated struct.
- Add a wrapper for the Web Worker API to facilitate off-main-thread computation.

## Feature Extensions
- Implement a typed Cookie manager in the storage module.
- Add a request interceptor/middleware system to the http module.
- Create a focused set of Leptos-specific hooks for common browser patterns (e.g., use_window_size).
- Add support for IndexedDB via a simplified async wrapper.

## Testing and Quality
- Create a test suite using wasm-pack test for browser-based verification.
- Implement CI pipeline to ensure compatibility across Rust versions.
- Expand inline documentation with usage examples for every public function.

## Maintenance
- Audit web-sys feature flags to minimize binary size.
- Evaluate the impact of moving to the latest Leptos version (0.7+).
- Document the performance overhead of persistent signals.
