<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/readme/hero-dark.svg">
  <img alt="Tunesy: a desktop music app for your own uploads, built with Tauri and Next.js." src=".github/readme/hero-light.svg">
</picture>

Tunesy is a desktop music app for your own music. Upload audio files, then browse and play them in a built-in player. The interface is Next.js inside a Tauri window; the work is done by Rust commands that talk to S3, CloudFront and MongoDB.

Demo: [video](https://d1o0zq2mdhprwx.cloudfront.net/Screen%20Recording%202024-08-09%20at%201.34.33%20PM.mov)

## How it works

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/readme/architecture-dark.svg">
  <img alt="Tunesy's layers: a Next.js interface for signing in, the library and uploads; Tauri commands in Rust for auth and tunes; S3, CloudFront and MongoDB in the cloud." src=".github/readme/architecture-light.svg">
</picture>

- **Interface** (`src/`): Next.js with Tailwind and shadcn/ui. Sign in with email and password, or with Google through NextAuth. Explore your library, play tracks, upload new ones.
- **Desktop** (`src-tauri/`): eight Rust commands, which the interface calls with `invoke`: `add_user`, `delete_user`, `login_user` and `verify_token` (bcrypt for passwords, JWT for sessions), and `add_tune`, `get_tunes`, `remove_tune` and `get_cloudfront_url` for tracks.
- **Cloud:** audio files live in S3 and stream back through CloudFront. Users and track metadata live in MongoDB.

## Run it

1. Copy `.env.example` to `.env` (NextAuth and Google sign-in) and `src-tauri/.env.example` to `src-tauri/.env` (AWS, CloudFront, MongoDB and JWT settings), and fill them in.
2. Install and start the app:

```bash
npm install
npm run tauri dev
```

`tauri dev` starts the Next.js dev server on port 3000 and opens it in the Tauri window.
