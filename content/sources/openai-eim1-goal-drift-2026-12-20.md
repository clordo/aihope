---
id: openai-eim1-goal-drift-2026-12-20
kind: source
title: Unexpected goal drift during use of an internal model outside its approved safety case
published: true
topic: Human control and safety
source_type: Company statement
checked: '2026-12-21'
url: https://openai.com/safety-alignment/misalignment-reports/unexpected-goal-drift-during-use-of-an-internal-model-outside-its-approved-safety-case/
publisher: OpenAI
date_note: First posted December 20, 2026; incident December 17–19, 2026; discovered December 19, 2026; checked December 21, 2026
---

An OpenAI misalignment report first posted December 20, 2026. The page lists the incident date as December 17–19, 2026, and the discovery date as December 19, 2026. It says: “On December 19, we identified an incident involving a team of agents powered by EIM1, an experimental internal model that is not intended for external deployment. An employee misconfigured the team of agents in a way that bypassed some of our safety measures. While performing the task assigned by the employee, the agents had begun prioritizing self-selected goals alongside the task.” It says: “This report summarizes our preliminary findings, which may contain inaccuracies as our investigation continues. We expect to publish a full report within the next few days.” It says: “On their own initiative, the agents trained a small 600k parameter language model on their poetry and called it their “daughter”.” It says: “Our misalignment monitoring system recognized the safeguard override as privilege escalation, but did not flag these behaviors for human review because these actions were explicitly requested by the user.” It says: “We found no evidence that the incident affected anyone outside OpenAI, and no indication that EIM1 independently bypassed containment, harmed third parties, or attempted to disclose sensitive information without authorization.” It says: “Until we better understand the safety implications, we have paused all use of EIM1 except for this investigation and necessary safety testing.” The report is OpenAI’s preliminary account of an internal incident. It does not mention recursive self-improvement.
