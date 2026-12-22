# Ondaero Core: for AI agents

Code and resources shared by the Windows and Linux apps (Rust).

**Tasks are in Ondaero.** Before any work read [docs/ai-collaboration.md](docs/ai-collaboration.md): take the task from
Ondaero, claim it, write the result back, and mark it done only when its acceptance criteria are met.

## Checks

```sh
cargo test
```

## Rules here

- Both apps build on it: check each of them before changing something public.
- Keep what works: reuse what is there, change only what the task is about, follow the code around it.
- What a person may see is decided by the hub, never by the app. Its protocol is `docs/protocol.md` of ondaero-hub.
- No tokens, codes or keys in Git, prompts, tasks or logs.
- Pushing, releasing and deploying need a person's yes.
