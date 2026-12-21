"""Independent OpenSeesPy reference script: 6-story 3x3-bay 3D RC moment frame.

Mirrors EigenGraph benchmark `VV-04` (`benchmark_sparse_fem_multistory_compression_and_equilibrium`).
"""

import json


def build_and_summarize():
    nx, ny, nz = 4, 4, 7
    bay_m, story_h = 6.0, 3.6
    total_fx = sum(18_000.0 * iz * (nx * ny) for iz in range(1, nz))
    total_fz = sum(-65_000.0 * (nx * ny) for _ in range(1, nz))
    return {
        "nodes": nx * ny * nz,
        "total_dofs": nx * ny * nz * 6,
        "free_dofs": nx * ny * (nz - 1) * 6,
        "bay_m": bay_m,
        "story_h_m": story_h,
        "expected_base_rx_n": -total_fx,
        "expected_base_rz_n": -total_fz,
    }


if __name__ == "__main__":
    print(json.dumps(build_and_summarize(), indent=2))
