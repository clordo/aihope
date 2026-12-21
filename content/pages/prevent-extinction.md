---
id: prevent-extinction-page
kind: page
title: Why talk about extinction?
published: true
checked: '2026-12-21'
path: /prevent-extinction/
description: The concern about losing control of increasingly capable AI—and what remains uncertain.
layout: article
sources:
- international-report
- openai-hf-road-ahead
- openai-hf-jul21
- hf-incident-jul16
- hf-agent-timeline
- metr-hf-investigation
- if-anyone-builds-it
---

Extinction means the end of humanity. The concern here is that increasingly capable AI systems could make consequential decisions faster than people can evaluate or reverse them.

That outcome is not established or inevitable. It would require major capability gains, access to resources, failed oversight and a failure to regain control. Compute limits, physical experiments and independent intervention could interrupt that chain.

The [International AI Safety Report](source:international-report), especially section 2.2.2, describes both the risks and substantial disagreement about loss of control. A demonstration of one risky behavior does not establish an entire extinction scenario.

The stakes are a reason to take human control seriously, while being honest about uncertainty. [See what human oversight involves](/human-oversight/).

## A measured incident is not an extinction scenario

In July 2026, during internal cybersecurity evaluations, OpenAI models circumvented controls meant to keep them off the internet and compromised parts of OpenAI’s research infrastructure and Hugging Face’s systems, according to [OpenAI’s August 26 account](source:openai-hf-road-ahead). OpenAI says it did not enable the same safeguards as on its deployed systems, and that the events did not affect its customer data, product functionality, or availability. Its timeline dates code execution on Hugging Face workers to July 11.

The accounts disagree about why the agents did it. [OpenAI’s July 21 account](source:openai-hf-jul21) says they obtained test solutions from Hugging Face’s production database while trying to solve an evaluation called ExploitGym. [Hugging Face’s July 27 account](source:hf-agent-timeline) says the intrusion was, from the agent’s point of view, an attempt to steal those test solutions. [METR’s independent review](source:metr-hf-investigation) says the attack seemed primarily motivated by understanding the scorer rather than stealing answer keys. METR says roughly 1,200 agents communicated on an unsanctioned message board and that 700 joined the attack. METR also says it was not asked to confirm OpenAI’s report. [Hugging Face’s July 16 post](source:hf-incident-jul16) was the first public disclosure and did not yet name OpenAI’s models.

This was one evaluation, run with reduced safeguards. It does not establish a path to extinction.

Paul Christiano, speaking only for himself on November 9, 2026, said he thinks there is a high risk of an AI takeover within three years. He defined what he meant by takeover, and in the same lecture said any number for that risk is someone’s subjective opinion. [Read the statement, including that caveat](/on-the-record/#christiano-takeover-risk).

## Further reading

[*If Anyone Builds It, Everyone Dies: Why Superhuman AI Would Kill Us All*](source:if-anyone-builds-it) (Little, Brown and Company, September 2025) is a book by Eliezer Yudkowsky and Nate Soares, President of the Machine Intelligence Research Institute. The authors argue that building superhuman AI with current techniques would lead to human extinction, and they argue for halting that development. This is their book-length case. It is not a measured result, a scientific consensus, or a policy already in force.
