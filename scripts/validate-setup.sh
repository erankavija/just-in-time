#!/bin/bash
# Validation script for CI/CD setup

set -e

echo "🔍 Validating CI/CD Setup..."
echo

# Check files exist
echo "📁 Checking required files..."
files=(
    ".github/workflows/ci.yml"
    ".github/workflows/release-publish.yml"
    ".github/workflows/release-artifacts.yml"
    "INSTALL.md"
    "docs/how-to/deployment.md"
)

for file in "${files[@]}"; do
    if [ -f "$file" ]; then
        echo "  ✅ $file"
    else
        echo "  ❌ $file MISSING"
        exit 1
    fi
done

echo
echo "🔧 Checking Rust workspace..."
if cargo build --workspace --quiet 2>/dev/null; then
    echo "  ✅ Rust workspace builds successfully"
else
    echo "  ❌ Rust build failed"
    exit 1
fi

echo
echo "⚛️  Checking Web UI..."
if [ -f "web/package.json" ]; then
    echo "  ✅ Web UI package.json found"
else
    echo "  ❌ Web UI package.json missing"
    exit 1
fi

echo
echo "📝 Checking documentation..."
docs=("INSTALL.md" "docs/how-to/deployment.md" "README.md")
for doc in "${docs[@]}"; do
    if [ -f "$doc" ]; then
        lines=$(wc -l < "$doc")
        echo "  ✅ $doc ($lines lines)"
    else
        echo "  ❌ $doc missing"
        exit 1
    fi
done

echo
echo "✨ All validations passed!"
echo
echo "📋 Next steps:"
echo "  1. git add ."
echo "  2. git commit -m 'Add CI/CD pipeline'"
echo "  3. git push"
echo "  4. Create release: git tag -a v<product-version> from" \
    "crates/jit/Cargo.toml, then git push --tags"
echo "  5. Serve a repository: jit-server --data-dir .jit --bind 127.0.0.1:3000"
echo
