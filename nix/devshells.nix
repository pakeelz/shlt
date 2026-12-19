{
  pkgs,
  mkShell,
  pkg-config,
  rustc,
  cargo,
  rustfmt,
  clippy,
  rust-analyzer,
  openssl,
  libnotify,
}:

mkShell {
  nativeBuildInputs = [
    pkg-config
  ];

  buildInputs = [
    rustc
    cargo
    rustfmt
    clippy
    rust-analyzer
    openssl
    libnotify
  ];

  RUST_SRC_PATH = "${pkgs.rust.packages.stable.rustPlatform.rustLibSrc}";
}
