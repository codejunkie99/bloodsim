# BloodSim — Swarm Architecture & Blood v0.0.23 Guide

## Toolchain & Store Lock (CRITICAL)

- Blood binary: `/home/antigravity/.local/blood/blood` (add `export PATH="$HOME/.local/blood:$HOME/.local/bin:$HOME/.local/share/x86sim-dev/swift/usr/bin:$PATH"`).
- Repo root: `/home/antigravity/codejunkie99/bloodsim`.
- **CRITICAL FOR PARALLEL SWARM WORKERS**: Always wrap `blood` commands with `flock /tmp/bloodsim.lock` so concurrent workers never contend on `.blood/store`:
  ```sh
  flock /tmp/bloodsim.lock blood check src/your_dir/
  flock /tmp/bloodsim.lock blood test src/your_dir/your_tests.blood
  ```
- Inspect any Blood stdlib or dependency signature with:
  ```sh
  flock /tmp/bloodsim.lock blood map --sig 'binfmt.*'
  flock /tmp/bloodsim.lock blood show --docs std.sys.Fs
  ```

## Blood v0.0.23 Syntax Rules (Avoid Common Pitfalls)

1. **No `import` / `use` keywords.** Start every file with `namespace bloodsim.<mod>`. Call other namespaces via qualified paths (`bloodsim.types.UiTree`, `std.sys.Fs.read_bytes`, `image.png_encode`).
2. **Comments:** `//` and `///` ONLY. `/* ... */` is a syntax error! No semicolons `;`.
3. **Mutability:** `let x: u64 = 0` is mutable by default (`let mut` is rejected!). Wait — in parameters, `mut x: T` IS used and repeated at call sites (`foo(mut x)`). Dot-method receivers pass `mut` automatically (`v.push(item)`).
4. **Moves:** `move x: T` takes ownership; repeat `move` at call sites for non-Copy locals (`tree.add(move node)`).
5. **No `as` casts:** Use `.to_u8()`, `.to_u16()`, `.to_u32()`, `.to_u64()`, `.to_i32()`, `.to_i64()`, `.to_f32()`, `.to_f64()`.
6. **Number literals:** Suffix ambiguous literals (`0u8`, `1u32`, `0u64`, `0i32`, `0.0f32`) when type inference needs help.
7. **Error handling:** Functions declare `fails { ErrType }` and propagate with `?`. Handle with `expr ?? fallback` or `try { expr? } catch { ErrType { .. } => ... }`. Run `blood guide` if unsure of any syntax!
8. **Visibility & read borrows:** Exported symbols `pub`; internal helpers `priv` (never bare). Bare non-`Copy` parameters (`str`, `Vec<T>`, structs) are read borrows — call `.clone()` when moving them into a returned struct, or declare `move param: T`.
9. **Tests:** Put tests in `*_tests.blood` in your directory using `test "my_test" { std.test.assert_eq(...) }` (inside `test "..." { ... }`, `?` works with no `fails` row; check `blood guide` for exact assertion helpers).
10. **Zero `unsafe`:** Never use `std.Unsafe` or C FFI. Everything is pure safe Blood!

## Shared Core Types (`src/types.blood` — DO NOT EDIT without coordinator approval)

Namespace: `bloodsim.types`
- `DeviceModel`, `DeviceSpec`, `device_spec(model)`, `device_model_name(model)`, `parse_device_model(name)`
- `DeviceState`, `Appearance`, `Orientation`, `StatusBar`
- `SimColor`, `SimRect`
- `UiKind`, `TextWeight`, `Align`, `UiNode`, `UiTree` (`UiTree.new`, `UiTree.add`, `UiTree.attach`)
- `AxNode`, `FrameSnapshot`, `TouchPhase`, `TouchEvent`
- `AppBundleInfo`, `SimDeviceRecord`

## Disjoint Swarm Ownership Map

| Worker | Owned Directory / Files | Namespace(s) |
|---|---|---|
| `macho` | `src/macho/*.blood` | `bloodsim.macho` |
| `arm64` | `src/arm64/*.blood` | `bloodsim.arm64` |
| `swiftui` | `src/swiftui/*.blood` | `bloodsim.swiftui` |
| `render` | `src/render/*.blood` | `bloodsim.render` |
| `verify` | `src/verify/*.blood` | `bloodsim.verify` |
| `coordinator` | `main.blood`, `src/types.blood`, `src/sim/*.blood`, `src/build/*.blood`, `src/hub/*.blood`, `src/mcp/*.blood`, `examples/`, `README.md` | `bloodsim`, `bloodsim.sim`, `bloodsim.build`, `bloodsim.hub`, `bloodsim.mcp` |
