#!/usr/bin/env node
import { cli } from "./index.js";

const env = process.env.LC_ALL || process.env.LC_MESSAGES || process.env.LANG || Intl.DateTimeFormat().resolvedOptions().locale;
const { code, text } = cli(process.argv.slice(2), { lang: env.toLowerCase().startsWith("tr") ? "tr" : "en", color: Boolean(process.stdout.isTTY) && !process.env.NO_COLOR });
process.stdout.on("error", () => process.exit(0)); // qn ... | head
(code ? process.stderr : process.stdout).write(text + "\n");
process.exitCode = code;
