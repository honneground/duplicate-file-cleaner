import { execFileSync } from "node:child_process";
import path from "node:path";

const PUBKEY = "5IQy82TUNN8dbU6061vHsEdmWQu440uZSve3c4pjclI=";
const script = path.resolve(process.cwd(), "core", "scripts", "sign-release.mjs");
execFileSync(process.execPath, [script, "--pubkey", PUBKEY, ...process.argv.slice(2)], {
  stdio: "inherit",
});
