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
cargo install --path .
```

#### Commands

```bash
commitment-issues install-hook      // enable for current repo
git commit --no-verify              // skip the check 
commitment-issues check             // manual check
commitment-issues uninstall-hook    // uninstall the hook
```

