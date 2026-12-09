---
id: what-is-rsi
kind: page
title: What is recursive self-improvement in AI?
published: true
checked: '2026-12-09'
path: /what-is-rsi/
description: A plain-language explanation of RSI, three contrasting examples, and the decisions where humans can
  intervene.
layout: article
sources:
- anthropic-loop
- openai-window
- anthropic-measurement
video: rsi-introduction
---

Imagine an AI helps a lab design its next model. If that new model can do the same research better, its work could help produce a still more capable successor. Repeating that feedback loop is recursive self-improvement. People disagree about how quickly the loop could run and how much control its operators would retain.

Compare the [Anthropic analysis](source:anthropic-loop) and [OpenAI’s fully autonomous definition](source:openai-window) in their original context.

## Three examples, three different cases

| What happens? | How this draft treats it |
| --- | --- |
| A doctor uses AI to draft a patient letter. | Ordinary AI use. There is no successor-building loop. |
| A lab assistant suggests an experiment; scientists choose it, validate the result and decide whether to train a successor. | AI-assisted research. Meaningful human review must be demonstrated. |
| Successive systems select improvements, evaluate them and initiate the next generation under a standing authorization. | The illustrative target of the proposed ban. A one-time click can delegate an entire loop. |

## What changes technically?

Inference-time adaptation and fine-tuning are not automatically autonomous succession. AI-assisted research, automated R&D and sustained autonomous successor-building describe different degrees of delegation. A model need not rewrite its own weights: improvements might affect training methods, evaluations or the software used to build a successor.

Authors use RSI at different thresholds. Compare [Anthropic’s broader feedback-loop discussion](source:anthropic-loop) with [OpenAI’s phrase “fully autonomous”](source:openai-window). For a capability claim, ask which task was tested, when, under what conditions, and with how much human assistance.

## Where people can intervene

People can select experiments, control compute access, commission independent evaluations and refuse the next run. Those are practical intervention points, not a guarantee that all risks can be detected. [See the oversight checklist](/human-oversight/).

[Read what the proposed ban would cover](/proposal/).
