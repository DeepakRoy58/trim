name: pull request template
description: standard pr template
title: ""
body:
  - type: checkboxes
    id: checklist
    attributes:
      label: pr checklist
      options:
        - label: commit messages follow rules (lowercase, <60 chars, no period, no banned words)
          required: true
        - label: cargo fmt --all --check passes
          required: true
        - label: cargo clippy --workspace -- -D warnings passes
          required: true
        - label: cargo test --workspace -- --test-threads=1 passes
          required: true
        - label: cargo build --workspace --release passes
          required: true
        - label: no private files staged (AGENTS.md, .agent/, .opencode/, opencode.json, .env, *.session.md)
          required: true
        - label: no em dashes, emojis, or ALL CAPS in code/comments/docs
          required: true
        - label: commit message is lowercase, present tense, <60 chars, no period
          required: true

  - type: textarea
    id: summary
    attributes:
      label: what does this pr do
      description: one or two sentences describing the change
      placeholder: |
        add limit/freeze keys to trim-tui app rows

  - type: textarea
    id: testing
    attributes:
      label: how was this tested
      description: what commands did you run, what did you verify
      placeholder: |
        ran ./target/release/trim limit firefox 2gib
        verified memory.high set to 2147483648
        ran ./target/release/trim undo
        verified cap removed

  - type: textarea
    id: screenshots
    attributes:
      label: screenshots (if ui change)
      description: attach screenshots or recordings
      placeholder: drag and drop or paste images