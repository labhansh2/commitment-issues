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

#### Example

![demo](demo.png)

