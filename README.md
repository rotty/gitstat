# gitstatus

This is a Rust re-implementation of `gitstatus.py`, part of
[zsh-git-prompt], taking some inspiration for the alternative Haskell
implementation included with [zsh-git-prompt]. It can be used as a
drop-in replacement for the Python script.

The current differences to `gitstatus.py` are:

- Implemented with the Rust [libgit2 bindings], so the binary is
  self-contained and does not fork git, which should be beneficial for
  performance.
- Handles unborn branches, so you get a status for a
  freshly-initialized repository. For an unborn branch, a question
  mark (`?`) is shown as a branch name.

[zsh-git-prompt]: https://github.com/olivierverdier/zsh-git-prompt
[libgit2 bindings]: https://crates.io/crates/git2

## Prompt structure

Please refer to the [zsh-git-prompt's README] for information on the
status information shown.

[zsh-git-prompt's README]: https://github.com/olivierverdier/zsh-git-prompt/blob/master/README.md

## Installation

1. You need a Rust toolchain to build `gitstat`; the easiest way
   obtain a recent one is via [rustup]. This will provide you with
   `cargo`, Rust's package manager, which you'll invoke below to build
   and/or install `gitstat`.

2. `gitstat` is deliberately not published to [crates.io], as it
   cannot be installed by a one-shot `cargo install` invocation. Once
   you have cloned the repository, you can install it via:

   ```sh
   cargo xtask install
   ```

   This will place the `gitstat` binary in `~/.local/bin/gitstat` and
   the `zsh` snippet in `~/.local/share/gitstat/zshrc.sh` (see below
   for integrating it into your zsh prompt).

   You can also create a distribution "bundle" for installation on
   another machine, like this.

   ```sh
   cargo xtask bundle --prefix=/usr/local --target x86_64-unknown-linux-musl
   ```

   This will place a `gitstat-VERSION.tar.gz` file in your current
   directory. See `cargo xtask help bundle` for more information. The
   `--prefix` and `--target` flags are optional, and can be left out.

   Note that by using Rust's MUSL target (as in the above example),
   the created bundle will contain a completely standalone binary,
   which depends only on the Linux kernel's system call ABI. This is
   an attractive option for deploying to other Linux machines that run
   a different (including older or newer) distribution.

3. As with [zsh-git-prompt], source the file `zshrc.sh` from your
    `~/.zshrc` config file, and configure your prompt. So, somewhere
    in `~/.zshrc`, you should have:

    ```sh
    source ~/.local/share/gitstat/zshrc.sh
    # an example prompt
    PROMPT='%B%m%~%b$(git_super_status) %# '
    ```

    Instead of allowing choosing between different implementations, as
    [zsh-git-prompt] does, you can set `GITSTAT_COMMAND`, which should
    work also when referring to `gitstatus.py`, but then you'd lose
    all the performance goodness.

[rustup]: https://rustup.rs/
[crates.io]: https://crates.io/

## License

The code and documentation of `gitstat` is [free
software](https://www.gnu.org/philosophy/free-sw.html), licensed under
the [MIT license]. It includes a variant of the `zshrc.sh` script from
[zsh-git-prompt], which is also provided under the [MIT license].

[MIT license]: ./LICENSE
