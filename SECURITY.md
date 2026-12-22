# Security

## Reporting a problem

Please do not open a public issue for a security problem. Email **hello@rustium.app** with "Security" in the subject line, and include:

- what the problem is and what someone could do with it,
- the steps to show it, or a small proof of concept,
- the Rustium Downloader version and whether it is Windows or Mac.

You will get a reply within a few days. We will keep you posted while we fix it, and credit you in the release notes if you would like that.

## Supported versions

Fixes go into the latest release. The app updates itself, so please check that a problem is still there in the latest version before you report it.

## What is in scope

- The Rustium Downloader app for Windows and Mac.
- The browser extension in `extension/`.
- The local servers the app runs: the player pages and media server for TVs and phones, and the link receiver for paired phones.
- The update check and the way updates are verified.

Problems in a crate we depend on are best reported to that project as well; tell us too, so we can update.
