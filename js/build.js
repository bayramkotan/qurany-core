// Builds js/qurany.wasm. Needs Rust with the wasm32-unknown-unknown target.
import { execFileSync } from "node:child_process";
import { copyFileSync, statSync } from "node:fs";

const target = "wasm32-unknown-unknown";
execFileSync("cargo", ["rustc", "--release", "--locked", "--lib", "--no-default-features", "--crate-type", "cdylib", "--target", target], { stdio: "inherit" });
copyFileSync(`${process.env.CARGO_TARGET_DIR ?? "target"}/${target}/release/qurany.wasm`, "js/qurany.wasm");
console.log(`js/qurany.wasm: ${Math.round(statSync("js/qurany.wasm").size / 1024)} KB`);
