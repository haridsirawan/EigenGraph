#!/usr/bin/env python3
"""4-bit QLoRA fine-tuning script for EigenThink (Qwen/Qwen3.5-9B) on GeoBIM/IFCX 23-tool data."""

from __future__ import annotations

import argparse
import os
from pathlib import Path


def main() -> None:
    ml_home = Path(os.environ.get("EIGENGRAPH_ML_HOME", str(Path.home() / "ml_runs" / "eigenthink-9b")))
    parser = argparse.ArgumentParser(description="Fine-tune Qwen/Qwen3.5-9B with 4-bit QLoRA for EigenThink.")
    parser.add_argument("--base-model", default="Qwen/Qwen3.5-9B")
    parser.add_argument("--dataset-dir", type=Path, default=ml_home / "datasets")
    parser.add_argument("--output-dir", type=Path, default=ml_home / "checkpoints" / "eigenthink-9b-lora")
    parser.add_argument("--merged-dir", type=Path, default=ml_home / "checkpoints" / "eigenthink-9b-merged")
    parser.add_argument("--epochs", type=int, default=3)
    parser.add_argument("--batch-size", type=int, default=2)
    parser.add_argument("--grad-accum", type=int, default=8)
    parser.add_argument("--lr", type=float, default=1.5e-4)
    parser.add_argument("--max-seq-len", type=int, default=2048)
    parser.add_argument("--lora-r", type=int, default=32)
    parser.add_argument("--lora-alpha", type=int, default=64)
    parser.add_argument("--merge", action="store_true", help="Merge LoRA adapter back into FP16 weights for MLC.")
    args = parser.parse_args()

    import torch
    from datasets import load_dataset
    from peft import LoraConfig, PeftModel, prepare_model_for_kbit_training
    from transformers import (
        AutoModelForCausalLM,
        AutoModelForImageTextToText,
        AutoTokenizer,
        BitsAndBytesConfig,
    )
    from trl import SFTConfig, SFTTrainer

    def load_qwen35_model(model_path: str, **kwargs):
        try:
            return AutoModelForImageTextToText.from_pretrained(model_path, **kwargs)
        except Exception:
            return AutoModelForCausalLM.from_pretrained(model_path, **kwargs)

    train_file = args.dataset_dir / "train.jsonl"
    eval_file = args.dataset_dir / "eval.jsonl"
    if not train_file.exists():
        raise FileNotFoundError(f"Training dataset not found: {train_file}")

    bnb_config = BitsAndBytesConfig(
        load_in_4bit=True,
        bnb_4bit_quant_type="nf4",
        bnb_4bit_use_double_quant=True,
        bnb_4bit_compute_dtype=torch.bfloat16,
    )

    tokenizer = AutoTokenizer.from_pretrained(args.base_model, trust_remote_code=True)
    if tokenizer.pad_token is None:
        tokenizer.pad_token = tokenizer.eos_token

    model = load_qwen35_model(
        args.base_model,
        quantization_config=bnb_config,
        device_map="auto",
        trust_remote_code=True,
    )
    model = prepare_model_for_kbit_training(model)

    lora_config = LoraConfig(
        r=args.lora_r,
        lora_alpha=args.lora_alpha,
        lora_dropout=0.05,
        bias="none",
        task_type="CAUSAL_LM",
        target_modules=[
            "q_proj",
            "k_proj",
            "v_proj",
            "o_proj",
            "gate_proj",
            "up_proj",
            "down_proj",
            "in_proj",
            "out_proj",
        ],
    )

    data_files = {"train": str(train_file)}
    if eval_file.exists():
        data_files["eval"] = str(eval_file)
    dataset = load_dataset("json", data_files=data_files)

    def format_chat(example: dict) -> dict[str, str]:
        rendered = tokenizer.apply_chat_template(
            example["messages"],
            tokenize=False,
            add_generation_prompt=False,
        )
        return {"text": rendered}

    dataset = dataset.map(format_chat, remove_columns=dataset["train"].column_names)

    args.output_dir.mkdir(parents=True, exist_ok=True)
    sft_args = SFTConfig(
        output_dir=str(args.output_dir),
        num_train_epochs=args.epochs,
        per_device_train_batch_size=args.batch_size,
        gradient_accumulation_steps=args.grad_accum,
        learning_rate=args.lr,
        lr_scheduler_type="cosine",
        warmup_ratio=0.05,
        bf16=torch.cuda.is_available() and torch.cuda.is_bf16_supported(),
        gradient_checkpointing=True,
        logging_steps=10,
        save_strategy="epoch",
        eval_strategy="epoch" if "eval" in dataset else "no",
        max_length=args.max_seq_len,
        dataset_text_field="text",
        report_to="none",
    )

    trainer = SFTTrainer(
        model=model,
        processing_class=tokenizer,
        args=sft_args,
        train_dataset=dataset["train"],
        eval_dataset=dataset.get("eval"),
        peft_config=lora_config,
    )
    trainer.train()
    trainer.save_model(str(args.output_dir))
    tokenizer.save_pretrained(str(args.output_dir))
    print(f"Saved EigenThink QLoRA adapter -> {args.output_dir}")

    if args.merge:
        del trainer, model
        if torch.cuda.is_available():
            torch.cuda.empty_cache()
        base = load_qwen35_model(
            args.base_model,
            torch_dtype=torch.float16,
            device_map="cpu",
            low_cpu_mem_usage=True,
            trust_remote_code=True,
        )
        peft_model = PeftModel.from_pretrained(base, str(args.output_dir))
        merged = peft_model.merge_and_unload()
        args.merged_dir.mkdir(parents=True, exist_ok=True)
        merged.save_pretrained(str(args.merged_dir), safe_serialization=True)
        tokenizer.save_pretrained(str(args.merged_dir))
        print(f"Merged EigenThink 9B FP16 weights -> {args.merged_dir}")


if __name__ == "__main__":
    main()
