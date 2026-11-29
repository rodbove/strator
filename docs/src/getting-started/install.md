# Install and run

At this time, you build Strator from the source code.

## Requirements

- [Rust](https://rustup.rs). The repository selects the correct Rust version for you.
- Git.
- On Linux, these system packages:
  `pkg-config`, `libudev-dev`, `libasound2-dev`, `libwayland-dev`, `libxkbcommon-dev`.
  The package names are for Debian and Ubuntu.
  Other distributions use similar names.

## Build and start Strator

1. Get the source code:

   ```sh
   git clone https://github.com/rodbove/strator.git
   cd strator
   ```

2. Start Strator:

   ```sh
   cargo run -p strator
   ```

   The first build takes some minutes.
   The next builds are faster.

3. The launcher window opens.

## Open a project at start

To open a project immediately, give the project folder:

```sh
cargo run -p strator -- path/to/MyGame
```
