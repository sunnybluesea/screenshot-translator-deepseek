#!/bin/bash
# 版本号统一管理脚本
# 用法:
#   ./bump-version.sh 0.2.0    - 设置版本号并提交 + 打 tag
#   ./bump-version.sh 0.2.0 -n - 仅更新文件，不提交

set -e

if [ -z "$1" ]; then
    echo "用法: ./bump-version.sh <新版本号> [-n]"
    echo "示例: ./bump-version.sh 0.2.0"
    echo "      ./bump-version.sh 0.2.0 -n  (仅更新文件)"
    exit 1
fi

NEW_VERSION="$1"
DRY_RUN=false
if [ "$2" = "-n" ]; then
    DRY_RUN=true
fi

echo "==> 更新版本号到 $NEW_VERSION"

# 更新 Cargo.toml
sed -i "s/^version = \".*\"/version = \"$NEW_VERSION\"/" src-tauri/Cargo.toml
echo "  src-tauri/Cargo.toml  ✓"

# 更新 package.json
sed -i "s/\"version\": \".*\"/\"version\": \"$NEW_VERSION\"/" package.json
echo "  package.json  ✓"

# 更新 tauri.conf.json
sed -i "s/\"version\": \".*\"/\"version\": \"$NEW_VERSION\"/" src-tauri/tauri.conf.json
echo "  src-tauri/tauri.conf.json  ✓"

if [ "$DRY_RUN" = true ]; then
    echo "==> 文件已更新 (未提交)"
    exit 0
fi

echo ""
echo "==> 提交变更..."
git add src-tauri/Cargo.toml package.json src-tauri/tauri.conf.json
git commit -m "chore: bump version to $NEW_VERSION"

echo "==> 创建 tag v$NEW_VERSION..."
git tag "v$NEW_VERSION"

echo ""
echo "==> 完成！运行以下命令推送:"
echo "  git push --follow-tags"
