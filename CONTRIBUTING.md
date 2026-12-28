# Contributing to SAGE

Everyone is welcome: new scenes, clocks, fixes and ideas.

Nobody changes `main` directly. You propose a change, and it goes in once @sagnikvolt approves it.

1. Fork this repository and make a branch in your fork.
2. Make your change. The README says how to build, and how to add a scene.
3. Run `cargo test --release`.
4. Open a pull request. Say what it does, and add a screenshot if it can be seen.

For a bug or an idea, open an issue. For a bug, add your Windows version, your graphics card and `sage.log` if there is one.

## Rules for scenes

- Only your own work: no characters, logos or art that belong to someone else.
- Moved by the shader, without video. A painting is fine (see `src/more/`), up to about 2 MB, so that the program stays small.
- Easy on the graphics card: it runs all day behind other windows.

## Licence

SAGE has the [MIT licence](LICENSE). What you contribute gets the same one.
