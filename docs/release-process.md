# Rust crate release process

The public package is gigachess on crates.io. Releases are manual,
exact-source and require owner authorization. No tag is created until
qualification and review are accepted. This supersedes historical
tag-triggered/local-server procedures.

1. Use the dedicated candidate branch. Update manifest/lock, README,
   changelog, migration and release notes; preserve valid Board96/moves2.
2. Complete hosted correctness, feature, allocation, safety, performance
   and package qualification. Compare exact published baseline, retain
   raw samples, parity, A/A controls and every regression flag. A
   cancelled job is not success.
3. Require the exact candidate six-platform, dual-backend prepublication workflow
   and package job to succeed. Inspect raw timing evidence; no averaging
   away regressions. Verify archive filename, commit and SHA-256.
4. Confirm the candidate incorporates current main history. Do not
   mutate a qualified revision after acceptance. Verify the version and
   tag do not exist and trusted publisher environment requires owner
   approval. Re-run exact qualification for any source changes.
5. Once explicitly authorized, promote the exact accepted commit to
   main and create the matching immutable version tag. Dispatch release.yml
   with exact version, source and qualification run. The protected
   environment must be approved separately. No token is printed or stored.
6. The workflow reproduces the archive before obtaining a short-lived
   registry token, publishes and verifies registry bytes/checksum before
   creating the GitHub release. Check fresh registry-only consumers and
   update downstream package pins only after verification.

Local development, compilation, tests, profiling and diagnostic benchmarks
are permitted on authorized development machines. Final release acceptance
requires the exact hosted GitHub Actions qualification and packaged-consumer
verification. Local measurements are supplementary and never replace the
hosted platform/backend receipts. No publication authorization is implied
by this document.
