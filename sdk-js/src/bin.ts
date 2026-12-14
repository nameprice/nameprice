#!/usr/bin/env node
// 命令行的入口 —— bin 指到这里。
import { main } from './cli.js';

main().then((code) => {
  process.exitCode = code;
});
