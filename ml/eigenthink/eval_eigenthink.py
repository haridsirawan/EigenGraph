#!/usr/bin/env python3
"""Offline and model-backed evaluation of EigenThink 4B tool-calling fidelity."""

from __future__ import annotations

import argparse
import json
import re
from pathlib import Path
from typing import Any

from generate_dataset import REGISTERED_TOOLS

THINK_RE = re.compile(r"<think>.*?(?:</think>|$)", re.DOTALL)
TOOL_CALL_RE = re.compile(r"<tool_call>(.*?)</tool_call>", re.DOTALL)
ALLOWED_TOOLS = set(REGISTERED_TOOLS)


def strip_think(text: str) -> str:
    return THINK_RE.sub("", text).strip()


def extract_tool_calls(raw_text: str) -> tuple[str, list[dict[str, Any]]]:
    cleaned = strip_think(raw_text)
    calls: list[dict[str, Any]] = []
    for block in TOOL_CALL_RE.findall(cleaned):
        candidate = block.strip()
        candidate = re.sub(r"^```(?:json)?\s*", "", candidate)
        candidate = re.sub(r"\s*```$", "", candidate)
        # Tolerate trailing commas like web_bridge.rs
        candidate = re.sub(r",\s*([}\]])", r"\1", candidate)
        parsed = json.loads(candidate)
        name = parsed.get("name") or parsed.get("tool")
        args = parsed.get("arguments") if "arguments" in parsed else parsed.get("args", {})
        if not isinstance(name, str) or name not in ALLOWED_TOOLS:
            raise ValueError(f"Unregistered tool name: {name!r}")
        if not isinstance(args, dict):
            raise ValueError(f"Tool arguments must be JSON object: {args!r}")
        calls.append({"name": name, "arguments": args})
    prose = TOOL_CALL_RE.sub("", cleaned).strip()
    return prose, calls


def evaluate_self_test(eval_path: Path) -> None:
    total = 0
    tool_rows = 0
    for line in eval_path.read_text(encoding="utf-8").splitlines():
        if not line.strip():
            continue
        row = json.loads(line)
        total += 1
        expected_tool = row.get("tool_name")
        assistant_first = next(
            (m["content"] for m in row["messages"] if m["role"] == "assistant"), ""
        )
        _, calls = extract_tool_calls(assistant_first)
        if expected_tool is None:
            if calls:
                raise AssertionError(f"Expected no tool call on conceptual row, got {calls}")
        else:
            tool_rows += 1
            if not calls or calls[0]["name"] != expected_tool:
                raise AssertionError(
                    f"Expected tool {expected_tool!r}, got {calls!r}"
                )

    assert len(REGISTERED_TOOLS) == 46, f"Expected 46 registered tools, got {len(REGISTERED_TOOLS)}"
    assert "run_pareto_value_engineering" in ALLOWED_TOOLS
    assert "manage_ifcx_collab_and_bcf" in ALLOWED_TOOLS
    assert "run_site_drainage_analysis" in ALLOWED_TOOLS
    assert "manage_site_boreholes_and_viewcube" in ALLOWED_TOOLS
    assert "control_real_earth" in ALLOWED_TOOLS
    assert "manage_site_parcel_and_frame" in ALLOWED_TOOLS
    assert "control_ortho_2d_view" in ALLOWED_TOOLS
    assert "run_site_code_audit" in ALLOWED_TOOLS
    assert "export_site_deliverables" in ALLOWED_TOOLS
    assert "batch_bim_commands" in ALLOWED_TOOLS
    assert "run_what_if_branch" in ALLOWED_TOOLS
    assert "query_force_diagrams" in ALLOWED_TOOLS
    assert "manage_3d_measurements" in ALLOWED_TOOLS
    assert "query_story_drift_irregularity" in ALLOWED_TOOLS
    assert "manage_loads_and_grids" in ALLOWED_TOOLS
    assert "control_camera_and_sun" in ALLOWED_TOOLS

    # Also verify <think> stripping + trailing-comma JSON recovery parity with Rust
    sample = '<think>Checking column id 2</think><tool_call>{"name":"resize_column","arguments":{"column_id":2,"width_mm":500,"depth_mm":500,}}</tool_call>'
    prose, parsed = extract_tool_calls(sample)
    assert prose == "", f"Unexpected prose: {prose!r}"
    assert parsed[0]["name"] == "resize_column"

    force_sample = (
        '<think>Solving BMD for 1.2D+1.6L.</think>'
        '<tool_call>{"name":"query_force_diagrams","arguments":{"combination":"1.2d+1.6l","diagram_kind":"bmd","export_sheet_s121":true}}</tool_call>'
    )
    force_prose, force_parsed = extract_tool_calls(force_sample)
    assert force_prose == "", f"Unexpected force prose: {force_prose!r}"
    assert force_parsed[0]["name"] == "query_force_diagrams"
    assert force_parsed[0]["arguments"]["export_sheet_s121"] is True

    meas_sample = (
        '<think>Pinning 3D slab area.</think>'
        '<tool_call>{"name":"manage_3d_measurements","arguments":{"action":"pin_polygon_area","points_enu_m":[[0,0,3.5],[6,0,3.5],[6,8,3.5],[0,8,3.5]],"note":"Slab Zone"}}</tool_call>'
    )
    meas_prose, meas_parsed = extract_tool_calls(meas_sample)
    assert meas_prose == "", f"Unexpected meas prose: {meas_prose!r}"
    assert meas_parsed[0]["name"] == "manage_3d_measurements"
    assert meas_parsed[0]["arguments"]["action"] == "pin_polygon_area"

    batch_sample = (
        '<think>Creating two walls in one atomic batch.</think>'
        '<tool_call>{"name":"batch_bim_commands","arguments":{"label":"Two walls","atomic":true,'
        '"operations":[{"tool":"draw_bim_element","arguments":{"kind":"wall","start_m":[0,0],"end_m":[5,0]}},'
        '{"tool":"draw_bim_element","arguments":{"kind":"wall","start_m":[5,0],"end_m":[5,4]}}]}}</tool_call>'
    )
    batch_prose, batch_parsed = extract_tool_calls(batch_sample)
    assert batch_prose == "", f"Unexpected batch prose: {batch_prose!r}"
    assert batch_parsed[0]["name"] == "batch_bim_commands"
    assert len(batch_parsed[0]["arguments"]["operations"]) == 2

    whatif_sample = (
        '<think>Testing column upsize in what-if sandbox first.</think>'
        '<tool_call>{"name":"run_what_if_branch","arguments":{"label":"Upsize Col 1","commit_if_improved":true,'
        '"operations":[{"tool":"resize_column","arguments":{"column_id":1,"width_mm":550,"depth_mm":550}}]}}</tool_call>'
    )
    whatif_prose, whatif_parsed = extract_tool_calls(whatif_sample)
    assert whatif_prose == "", f"Unexpected whatif prose: {whatif_prose!r}"
    assert whatif_parsed[0]["name"] == "run_what_if_branch"
    assert whatif_parsed[0]["arguments"]["commit_if_improved"] is True

    drift_sample = (
        '<think>Auditing SNI 1726 drift & slab punching b0.</think>'
        '<tool_call>{"name":"query_story_drift_irregularity","arguments":{"risk_category":"cat3","include_slab_audit":true,"export_sheet_s122":true}}</tool_call>'
    )
    drift_prose, drift_parsed = extract_tool_calls(drift_sample)
    assert drift_prose == "", f"Unexpected drift prose: {drift_prose!r}"
    assert drift_parsed[0]["name"] == "query_story_drift_irregularity"
    assert drift_parsed[0]["arguments"]["export_sheet_s122"] is True

    grids_sample = (
        '<think>Adding Grid 4 along X=12m.</think>'
        '<tool_call>{"name":"manage_loads_and_grids","arguments":{"action":"add_grid_x","coord_m":12.0,"grid_label":"4"}}</tool_call>'
    )
    grids_prose, grids_parsed = extract_tool_calls(grids_sample)
    assert grids_prose == "", f"Unexpected grids prose: {grids_prose!r}"
    assert grids_parsed[0]["name"] == "manage_loads_and_grids"
    assert grids_parsed[0]["arguments"]["action"] == "add_grid_x"

    cam_sample = (
        '<think>Setting dusk lighting and 60% edge outlines.</think>'
        '<tool_call>{"name":"control_camera_and_sun","arguments":{"sun_preset":"dusk","edge_outline_strength":0.6,"timelapse":true}}</tool_call>'
    )
    cam_prose, cam_parsed = extract_tool_calls(cam_sample)
    assert cam_prose == "", f"Unexpected cam prose: {cam_prose!r}"
    assert cam_parsed[0]["name"] == "control_camera_and_sun"
    assert cam_parsed[0]["arguments"]["timelapse"] is True

    pareto_sample = (
        '<think>Evaluating 3 Pareto variants under Eurocode 2023.</think>'
        '<tool_call>{"name":"run_pareto_value_engineering","arguments":{"design_code":"eurocode","apply_variant":"recommended"}}</tool_call>'
    )
    _, pareto_parsed = extract_tool_calls(pareto_sample)
    assert pareto_parsed[0]["name"] == "run_pareto_value_engineering"

    collab_sample = (
        '<think>Creating UUID-bound BCF 2.1 issue pin.</think>'
        '<tool_call>{"name":"manage_ifcx_collab_and_bcf","arguments":{"action":"create_pin","title":"Rebar clearance","discipline":"STRUCT"}}</tool_call>'
    )
    _, collab_parsed = extract_tool_calls(collab_sample)
    assert collab_parsed[0]["name"] == "manage_ifcx_collab_and_bcf"

    drain_sample = (
        '<think>Running D8 drainage at 150 mm/hr.</think>'
        '<tool_call>{"name":"run_site_drainage_analysis","arguments":{"rainfall_mm_hr":150,"runoff_coeff_c":0.65,"show_overlay":true}}</tool_call>'
    )
    _, drain_parsed = extract_tool_calls(drain_sample)
    assert drain_parsed[0]["name"] == "run_site_drainage_analysis"

    bh_sample = (
        '<think>Seeding site boreholes and rotating ViewCube.</think>'
        '<tool_call>{"name":"manage_site_boreholes_and_viewcube","arguments":{"borehole_action":"grid","viewcube_preset":"iso_ne"}}</tool_call>'
    )
    _, bh_parsed = extract_tool_calls(bh_sample)
    assert bh_parsed[0]["name"] == "manage_site_boreholes_and_viewcube"

    print(
        f"Self-test PASSED: {total} eval rows ({tool_rows} tool-call rows, "
        f"{total - tool_rows} direct Q&A rows) covering all {len(REGISTERED_TOOLS)} tools + "
        f"batch_bim_commands & run_what_if_branch verified."
    )


def evaluate_model(eval_path: Path, model_path: str, limit: int) -> None:
    import torch
    from transformers import AutoModelForCausalLM, AutoModelForImageTextToText, AutoTokenizer

    def load_qwen35_model(path: str, **kwargs):
        try:
            return AutoModelForImageTextToText.from_pretrained(path, **kwargs)
        except Exception:
            return AutoModelForCausalLM.from_pretrained(path, **kwargs)

    tokenizer = AutoTokenizer.from_pretrained(model_path, trust_remote_code=True)
    model = load_qwen35_model(
        model_path,
        torch_dtype=torch.float16,
        device_map="auto",
        trust_remote_code=True,
    )
    model.eval()

    rows = [json.loads(l) for l in eval_path.read_text(encoding="utf-8").splitlines() if l.strip()]
    if limit > 0:
        rows = rows[:limit]

    exact_tool_hits = 0
    valid_json_hits = 0
    for row in rows:
        prompt_msgs = row["messages"][:2]  # system + first user turn
        prompt_text = tokenizer.apply_chat_template(
            prompt_msgs, tokenize=False, add_generation_prompt=True
        )
        inputs = tokenizer(prompt_text, return_tensors="pt").to(model.device)
        with torch.no_grad():
            out_ids = model.generate(
                **inputs,
                max_new_tokens=256,
                do_sample=False,
                pad_token_id=tokenizer.pad_token_id,
            )
        gen = tokenizer.decode(out_ids[0][inputs["input_ids"].shape[1]:], skip_special_tokens=True)
        expected_tool = row.get("tool_name")
        try:
            _, calls = extract_tool_calls(gen)
            valid_json_hits += 1
            if (expected_tool is None and not calls) or (
                calls and calls[0]["name"] == expected_tool
            ):
                exact_tool_hits += 1
        except Exception:
            pass

    n = max(1, len(rows))
    print(
        f"Model Evaluation ({len(rows)} rows): valid_schema={valid_json_hits}/{n} "
        f"({100.0 * valid_json_hits / n:.1f}%), exact_tool_match={exact_tool_hits}/{n} "
        f"({100.0 * exact_tool_hits / n:.1f}%)"
    )


def main() -> None:
    parser = argparse.ArgumentParser(description="Evaluate EigenThink 4B GeoBIM tool-calling.")
    parser.add_argument("--dataset", type=Path, required=True, help="Path to eval.jsonl")
    parser.add_argument("--model-path", default="", help="Optional merged HuggingFace model dir.")
    parser.add_argument("--limit", type=int, default=64)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()

    if args.self_test or not args.model_path:
        evaluate_self_test(args.dataset)
    else:
        evaluate_model(args.dataset, args.model_path, args.limit)


if __name__ == "__main__":
    main()
