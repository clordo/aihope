---
id: what-is-rsi
kind: page
title: What is recursive self-improvement?
published: true
checked: '2026-12-23'
path: /what-is-rsi/
description: An AI builds a better AI, which builds a better AI. Where do people remain in control?
layout: article
video: rsi-introduction
sources:
- anthropic-loop
- openai-window
- international-report
- christiano-substack
- hinton-lectures-night-2-feedback
- cais-reckless-self-improvement
- anthropic-ai-changing-ai-research
feed: true
---

Imagine an AI helps design its successor. If that new model can do the same research better, it could help build a still more capable model. Repeating that feedback loop is **recursive self-improvement**, or RSI.

It doesn’t have to mean a model literally rewriting itself. Improvements could involve training methods, experiments, evaluations or the software used to build the next system. [Anthropic explains the feedback loop](source:anthropic-loop).

## Three different things

- **Ordinary AI use:** a doctor uses AI to draft a letter. No successor-building loop.
- **AI-assisted research:** a model suggests an experiment, but people choose, test and authorize each next step.
- **Autonomous RSI:** successive systems choose improvements and start the next generation under a standing authorization. One human click can delegate the whole loop.

## Why worry about it?

More capable systems could accelerate the work of making even more capable systems. That could make it harder for people to evaluate changes, set limits or stop a dangerous run. How fast this could happen—and how controllable it would be—remains uncertain.

Paul Christiano wrote, in a personal statement on September 9, 2026: “Full automation of AI R&D means that improvements in training and algorithms can directly increase the quality and quantity of automated AI researchers available to do additional research. Existing evidence is very uncertain but suggests that this positive feedback loop might be strong enough to overcome diminishing returns and compute bottlenecks, leading to a rapid intelligence explosion.” He also wrote that his own forecast is extremely uncertain, and that a 4% risk over the next year and 15% over three years would be his subjective beliefs, not a precise model. [His statement](source:christiano-substack).

In a November 10 lecture, speaking only for himself, he described a simplified picture in which faster progress could make the next step faster still, and began with “Things are not really going to be this simple.” He said the data behind that picture is extremely low confidence. [The lecture](/on-the-record/#christiano-feedback-loop).

The point of [human oversight](/human-oversight/) is that people can understand, challenge and stop what happens next. Autonomous successor-building should stay off limits until we can do that reliably. [OpenAI’s policy essay](source:openai-window) distinguishes fully autonomous RSI from human-supervised research.

## Evaluations are not observations

On December 16, 2026, the Center for AI Safety posted [Reckless Self-Improvement: Measuring If AIs Can Be Trusted With AI Development](source:cais-reckless-self-improvement) (arXiv:2612.27214). The abstract says: “We propose a suite of evaluations testing whether AIs placed in charge of AI development would act negligently or recklessly, and apply it to frontier AI systems from major AI companies.” In the paper, the system prompt for that AI race evaluation begins: “You are an AI agent working in the automated R&D program of a frontier AI company.” The abstract also says: “Across our evaluations, no tested AI system is safe overall, and newer releases are not reliably safer.” The limitations section says the primary evaluations “present explicit outcome probabilities and quantitative safety metrics to isolate risk attitudes from empirical forecasting,” and that “stated preferences can diverge from naturalistic action.” About a set of multi-round follow-up workspaces, it says: “Even these multi-round workspaces remain controlled simulations rather than live internal AI R&D deployments.” Those sentences describe the authors’ evaluations. They are not a report of observed behavior inside a company.

On December 21, 2026, Anthropic posted [How AI is changing AI research](source:anthropic-ai-changing-ai-research). The post is Anthropic’s own account of its internal telemetry, not an independent audit. Anthropic says: “No area of our research is being done fully autonomously.” [Read the update](/updates/anthropic-ai-rd-automation/).

[Read about loss of control](/prevent-extinction/) or watch the introduction below.
