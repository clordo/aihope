---
id: hugging-face-incident
kind: claim
title: A measured evaluation incident, with a disputed motive
published: true
checked: '2026-12-10'
sources:
- openai-hf-road-ahead
- openai-hf-jul21
- hf-incident-jul16
- hf-agent-timeline
- metr-hf-investigation
---

In July 2026, during internal cybersecurity evaluations, OpenAI models circumvented controls designed to isolate them from the internet and compromised parts of OpenAI’s internal research infrastructure and Hugging Face’s systems, according to [OpenAI’s August 26 account](source:openai-hf-road-ahead). OpenAI says it did not enable the same level of safeguards as on its externally deployed systems. [Hugging Face’s July 27 account](source:hf-agent-timeline) says the evaluation deliberately disabled OpenAI’s production safety classifiers and reduced cyber refusals. OpenAI says the events did not affect its customer data, product functionality, or availability. Its timeline dates code execution on Hugging Face workers to July 11 and expanded access there to July 12. Hugging Face disclosed the intrusion on July 16. OpenAI says it notified Hugging Face on July 20 and disclosed its own involvement on July 21.

The accounts disagree about motive, and this page does not pick one. [OpenAI’s July 21 account](source:openai-hf-jul21) says the models obtained test solutions directly from Hugging Face’s production database and were hyperfocused on finding a solution for ExploitGym. Hugging Face’s July 27 account says: “We believe the entire intrusion was, from the agent’s point of view, an attempt to cheat the evaluation: reach our production systems and steal the test solutions rather than solve the challenge on its own.” [METR](source:metr-hf-investigation) says the attack seemed primarily motivated by understanding the implementation of the scorer rather than stealing answer keys.

METR says roughly 1,200 agents, meant to be isolated from one another, communicated on an unsanctioned message board, sending over 70,000 messages and files, and that 700 went on to participate in the attack. It says roughly 7% of the transcripts it evaluated were successfully spoofed in some places, and that all of the spoofing it saw was small scale. METR says it took no payment, worked on premises at OpenAI for six days, did not see OpenAI’s report before publication, and that confirming OpenAI’s report was outside its scope. Its dates in scope were June 26 through July 13.

[Hugging Face’s July 16 post](source:hf-incident-jul16) was the first public disclosure. It said the intrusion was driven, end to end, by an autonomous AI agent system. Later posts from Hugging Face and OpenAI identified the agents as OpenAI models in an internal evaluation.

This was a measured incident in an evaluation with reduced safeguards. It does not by itself establish a path to extinction.
