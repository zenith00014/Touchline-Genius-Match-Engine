# Asset handling

This directory is for approved, non-secret project assets only. No private production asset bundle is committed by this structural change.

## Classification
- **Public:** assets intentionally delivered to all players, such as approved UI icons and public team-independent artwork.
- **Restricted:** licensed, unreleased, paid, or internal assets. Store outside the public repository and serve through authenticated or signed access where appropriate.
- **Secret:** credentials, signing keys, private certificates, and access tokens. Never store these as repository assets.

## Rules
- Verify ownership and licence before adding an asset.
- Strip unnecessary metadata from images and documents.
- Do not assume minification, obfuscation, or an unusual file format prevents copying.
- Do not put secrets in filenames, metadata, source maps, or browser bundles.
- Keep originals and restricted files in access-controlled storage.
- Add only optimised, approved public assets to the eventual web build.
