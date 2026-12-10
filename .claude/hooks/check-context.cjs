#!/usr/bin/env node
// Stop hook: 只在對話 transcript 估計已達 context window 高比例時，
// 才注入留檔提醒（避免每次 Stop 都觸發造成迴圈）。
// 對應 CLAUDE.md：60-65% 提醒留檔，90% 為最後期限（必須執行）。

const fs = require('fs');

const CONTEXT_WINDOW_TOKENS = 200000;
const SOFT_TRIGGER_RATIO = 0.6;  // 60% -> 建議留檔
const HARD_TRIGGER_RATIO = 0.9;  // 90% -> 必須立即留檔
const BYTES_PER_TOKEN = 3.5; // 中英混合 JSON transcript 的粗估比例

let input = '';
process.stdin.on('data', (chunk) => { input += chunk; });
process.stdin.on('end', () => {
  try {
    const data = JSON.parse(input);
    const transcriptPath = data.transcript_path;

    if (!transcriptPath || !fs.existsSync(transcriptPath)) {
      process.exit(0);
    }

    const { size: bytes } = fs.statSync(transcriptPath);
    const estTokens = bytes / BYTES_PER_TOKEN;
    const ratio = estTokens / CONTEXT_WINDOW_TOKENS;

    if (ratio < SOFT_TRIGGER_RATIO) {
      process.exit(0);
    }

    const pct = Math.round(ratio * 100);
    let additionalContext;

    if (ratio >= HARD_TRIGGER_RATIO) {
      additionalContext =
        `【留檔提醒｜已達 90% 上限，必須立即執行】對話 transcript 約 ${Math.round(bytes / 1024)}KB（粗估已達 context window 的 ${pct}%）。` +
        `依 CLAUDE.md 規範，這是最後期限——請立刻依「留檔範本.md」的「整理目前進度」格式，` +
        `呼叫 Write 工具寫入 .claude/progress.md，完成後提醒使用者執行 /clear 並依範本接續工作，` +
        `不得再繼續其他任務。`;
    } else {
      additionalContext =
        `【留檔提醒】對話 transcript 約 ${Math.round(bytes / 1024)}KB（粗估已達 context window 的 ${pct}%，已超過 60-65% 門檻）。` +
        `依 CLAUDE.md 規範，建議完成當下階段任務後，依「留檔範本.md」的「整理目前進度」格式，` +
        `呼叫 Write 工具寫入 .claude/progress.md，完成後提醒使用者執行 /clear 並依範本接續工作。`;
    }

    process.stdout.write(JSON.stringify({
      hookSpecificOutput: {
        hookEventName: 'Stop',
        additionalContext,
      },
    }));

    process.exit(0);
  } catch (e) {
    process.exit(0);
  }
});
