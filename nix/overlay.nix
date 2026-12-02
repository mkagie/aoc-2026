final: prev: {
  toolchainDev = prev.symlinkJoin {
    name = "rust-toolchain-dev";
    paths = with prev; [
      rustc
      cargo
      clippy
      rustfmt
      rust-analyzer
    ];
  };
}
