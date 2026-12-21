# Independent OpenSeesPy Reference Verification Fixtures

This directory allows independent structural engineers, academic reviewers, and regulators to cross-validate EigenGraph's linear-elastic 3D frame, sparse CSR Block-Jacobi PCG, and code-compliance outputs against **OpenSeesPy** and textbook closed-form mechanics.

## Running Independently
```bash
python3 -m pip install openseespy
python3 verification/opensees_ref/cantilever_3d.py
python3 verification/opensees_ref/frame_6story_rc.py
```

## Automated CI Verification
`golden_cases.json` stores the canonical analytical & reference targets embedded and checked continuously by `src/core/vv_suite/` (`VV-10`) with strict tolerance bounds:
- Closed-form mechanics: `< 0.5%` relative error (`< 1e-10` for uniaxial bar)
- Independent OpenSeesPy / numerical parity: `< 2.0%` relative error
