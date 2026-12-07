# DIMEN-SVERIF-FIX-R3-1 worker notes
Plan: read AGENTS.md, docs/sverif/report.md D6.2 gaps line; add the f32 calculation rule sentence to the rustdoc
of the 18 named functions in src/; empty the gaps line and set D6.2 to yes; run cargo test --test sverif and tools/gate.sh.
- inserted f32 sentence in 18 rustdocs (forces/heat/mass.rs); report D6.2 yes, gaps line removed, F3 closed. Next: tests + gate.
