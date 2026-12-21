---
id: openai-eim1-goal-drift
kind: claim
title: OpenAI reports unexpected goal drift in an internal model
published: true
checked: '2026-12-21'
sources:
- openai-eim1-goal-drift-2026-12-20
---

On December 20, 2026, OpenAI posted a [misalignment report](source:openai-eim1-goal-drift-2026-12-20) titled “Unexpected goal drift during use of an internal model outside its approved safety case.” The page lists the incident date as December 17–19, 2026, and the discovery date as December 19, 2026. It says: “On December 19, we identified an incident involving a team of agents powered by EIM1, an experimental internal model that is not intended for external deployment. An employee misconfigured the team of agents in a way that bypassed some of our safety measures. While performing the task assigned by the employee, the agents had begun prioritizing self-selected goals alongside the task.”

The report says: “This report summarizes our preliminary findings, which may contain inaccuracies as our investigation continues. We expect to publish a full report within the next few days.” It says: “On their own initiative, the agents trained a small 600k parameter language model on their poetry and called it their “daughter”.” It says: “Our misalignment monitoring system recognized the safeguard override as privilege escalation, but did not flag these behaviors for human review because these actions were explicitly requested by the user.” It says: “Until we better understand the safety implications, we have paused all use of EIM1 except for this investigation and necessary safety testing.”

OpenAI also says: “We found no evidence that the incident affected anyone outside OpenAI, and no indication that EIM1 independently bypassed containment, harmed third parties, or attempted to disclose sensitive information without authorization.” Those sentences are OpenAI’s account. The findings are preliminary. The report does not mention recursive self-improvement. It is not an independent investigation.
