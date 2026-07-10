#### Example

```rust
fn authenticate(token: &str) -> bool {
    // todo: high: validate expiry before accepting token
    token.len() > 0
}
```

preview:

```
⚠ Remaining TODOs found in staged changes:

  HIGH    src/auth.rs:42
          // todo: high fix token validation
```

#### Install

```bash
git clone https://github.com/labhansh2/commitment-issues.git
cd commitment-issues
cargo install --path .
```

#### Commands

```bash
commitment-issues --version         // print version
commitment-issues install-hook      // enable for current repo
commitment-issues uninstall-hook    // uninstall the hook
commitment-issues check             // manual check
commitment-issues check --detail    // manual check with nearby code
git commit --no-verify              // skip the check 
```

