"""Independent OpenSeesPy verification script: pinned-end beam & Y-up modal column.

Matches EigenGraph V&V cases `VV-11` (`OPENSEES-PINNED-BEAM-6M`) and `VV-12`
(`OPENSEES-MODAL-COL-4M`) in `golden_cases.json`.
"""

import json
import math


def analytical_targets():
    # VV-11: WF300x150 6m beam under midspan Pz = -40 kN
    L_beam = 6.0
    Pz = -40_000.0
    E = 2.0e11
    Iy = 5.08e-6
    disp_pin = Pz * (L_beam ** 3) / (48.0 * E * Iy)
    disp_fix = Pz * (L_beam ** 3) / (192.0 * E * Iy)

    # VV-12: Vertical 4m Y-up WF300x150 cantilever with top Fy = -98.1 kN
    H_col = 4.0
    A = 46.78e-4
    rho = 7850.0
    m_top = (98_100.0 / 9.81) + 0.5 * (A * H_col * rho)
    k_lat = 3.0 * E * Iy / (H_col ** 3)
    t1_s = 2.0 * math.pi * math.sqrt(m_top / k_lat)

    return {
        "OPENSEES-PINNED-BEAM-6M": {
            "expected_disp_m": round(disp_pin, 7),
            "expected_fixed_disp_m": round(disp_fix, 7),
            "expected_pin_to_fix_ratio": round(disp_pin / disp_fix, 6),
        },
        "OPENSEES-MODAL-COL-4M": {
            "lumped_mass_kg": round(m_top, 4),
            "lateral_stiffness_n_per_m": round(k_lat, 2),
            "expected_t1_s": round(t1_s, 4),
        },
    }


def run_opensees_checks():
    targets = analytical_targets()
    try:
        import openseespy.opensees as ops
    except ImportError:
        print(json.dumps({"opensees_installed": False, "analytical": targets}, indent=2))
        return

    E, G = 2.0e11, 7.692307692e10
    A, Iy, Iz, J = 4.678e-3, 5.08e-6, 7.21e-5, 1.31e-7

    # 1. Fixed-fixed 6m beam with midspan Pz = -40 kN
    ops.wipe()
    ops.model("basic", "-ndm", 3, "-ndf", 6)
    ops.node(1, 0.0, 0.0, 0.0)
    ops.node(2, 3.0, 0.0, 0.0)
    ops.node(3, 6.0, 0.0, 0.0)
    ops.fix(1, 1, 1, 1, 1, 1, 1)
    ops.fix(3, 1, 1, 1, 1, 1, 1)
    ops.geomTransf("Linear", 1, 0.0, 0.0, 1.0)
    ops.element("elasticBeamColumn", 1, 1, 2, A, E, G, J, Iy, Iz, 1)
    ops.element("elasticBeamColumn", 2, 2, 3, A, E, G, J, Iy, Iz, 1)
    ops.timeSeries("Linear", 1)
    ops.pattern("Plain", 1, 1)
    ops.load(2, 0.0, 0.0, -40_000.0, 0.0, 0.0, 0.0)
    ops.system("BandGeneral")
    ops.numberer("RCM")
    ops.constraints("Plain")
    ops.integrator("LoadControl", 1.0)
    ops.algorithm("Linear")
    ops.analysis("Static")
    ops.analyze(1)
    uz_fix = ops.nodeDisp(2, 3)

    # 2. Simply-supported 6m beam (moment released at ends)
    ops.wipe()
    ops.model("basic", "-ndm", 3, "-ndf", 6)
    ops.node(1, 0.0, 0.0, 0.0)
    ops.node(2, 3.0, 0.0, 0.0)
    ops.node(3, 6.0, 0.0, 0.0)
    ops.fix(1, 1, 1, 1, 1, 0, 0)
    ops.fix(3, 1, 1, 1, 1, 0, 0)
    ops.geomTransf("Linear", 1, 0.0, 0.0, 1.0)
    ops.element("elasticBeamColumn", 1, 1, 2, A, E, G, J, Iy, Iz, 1)
    ops.element("elasticBeamColumn", 2, 2, 3, A, E, G, J, Iy, Iz, 1)
    ops.timeSeries("Linear", 1)
    ops.pattern("Plain", 1, 1)
    ops.load(2, 0.0, 0.0, -40_000.0, 0.0, 0.0, 0.0)
    ops.system("BandGeneral")
    ops.numberer("RCM")
    ops.constraints("Plain")
    ops.integrator("LoadControl", 1.0)
    ops.algorithm("Linear")
    ops.analysis("Static")
    ops.analyze(1)
    uz_pin = ops.nodeDisp(2, 3)

    # 3. Vertical 4m Y-up cantilever modal T1
    m_top = targets["OPENSEES-MODAL-COL-4M"]["lumped_mass_kg"]
    ops.wipe()
    ops.model("basic", "-ndm", 3, "-ndf", 6)
    ops.node(1, 0.0, 0.0, 0.0)
    ops.node(2, 0.0, 4.0, 0.0)
    ops.fix(1, 1, 1, 1, 1, 1, 1)
    ops.mass(2, m_top, m_top, m_top, 1e-2, 1e-2, 1e-2)
    ops.geomTransf("Linear", 1, 0.0, 0.0, 1.0)
    ops.element("elasticBeamColumn", 1, 1, 2, A, E, G, J, Iy, Iz, 1)
    lam = ops.eigen("-fullGenLapack", 1)[0]
    t1_ops = 2.0 * math.pi / math.sqrt(lam)

    print(
        json.dumps(
            {
                "opensees_installed": True,
                "uz_pin_m": uz_pin,
                "uz_fix_m": uz_fix,
                "pin_to_fix_ratio": uz_pin / uz_fix,
                "t1_s": t1_ops,
                "analytical": targets,
            },
            indent=2,
        )
    )


if __name__ == "__main__":
    run_opensees_checks()
