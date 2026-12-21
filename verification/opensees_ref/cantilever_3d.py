"""Independent OpenSeesPy verification script: 3D cantilever beam under tip load Pz.

Matches EigenGraph V&V case `VV-02` / `VV-10` (`golden_cases.json`).
"""

import json


def analytical_tip_response(length_m=4.0, p_z_n=-25_000.0, e_pa=2.0e11, iy_m4=5.08e-6):
    uz = p_z_n * (length_m ** 3) / (3.0 * e_pa * iy_m4)
    ry = -p_z_n * (length_m ** 2) / (2.0 * e_pa * iy_m4)
    return {"tip_uz_m": uz, "tip_ry_rad": ry}


def run_opensees_cantilever():
    try:
        import openseespy.opensees as ops
    except ImportError:
        print("OpenSeesPy not installed; printing analytical reference only.")
        print(json.dumps(analytical_tip_response(), indent=2))
        return

    L, Pz, E, G = 4.0, -25_000.0, 2.0e11, 7.692307692e10
    A, Iy, Iz, J = 4.678e-3, 5.08e-6, 7.21e-5, 1.31e-7

    ops.wipe()
    ops.model("basic", "-ndm", 3, "-ndf", 6)
    ops.node(1, 0.0, 0.0, 0.0)
    ops.node(2, L, 0.0, 0.0)
    ops.fix(1, 1, 1, 1, 1, 1, 1)
    ops.geomTransf("Linear", 1, 0.0, 0.0, 1.0)
    ops.element("elasticBeamColumn", 1, 1, 2, A, E, G, J, Iy, Iz, 1)
    ops.timeSeries("Linear", 1)
    ops.pattern("Plain", 1, 1)
    ops.load(2, 0.0, 0.0, Pz, 0.0, 0.0, 0.0)
    ops.system("BandGeneral")
    ops.numberer("RCM")
    ops.constraints("Plain")
    ops.integrator("LoadControl", 1.0)
    ops.algorithm("Linear")
    ops.analysis("Static")
    ops.analyze(1)

    print(
        json.dumps(
            {
                "tip_uz_m": ops.nodeDisp(2, 3),
                "tip_ry_rad": ops.nodeDisp(2, 5),
                "analytical": analytical_tip_response(L, Pz, E, Iy),
            },
            indent=2,
        )
    )


if __name__ == "__main__":
    run_opensees_cantilever()
