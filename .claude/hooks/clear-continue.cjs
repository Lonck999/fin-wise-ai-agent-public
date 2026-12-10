#!/usr/bin/env node
// SessionStart hook（matcher: clear）
// 當使用者執行 /clear 後，自動將「接續工作」提示注入新對話的 context，
// 等同自動送出「請讀取 .claude/progress.md，繼續之前的工作。」

process.stdout.write(JSON.stringify({
  hookSpecificOutput: {
    hookEventName: 'SessionStart',
    additionalContext: '請讀取 .claude/progress.md，繼續之前的工作。',
  },
}));

process.exit(0);
