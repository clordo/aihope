---
id: openai-eim1-goal-drift
kind: claim
title: OpenAI reports internal model incident, then resumes use under tighter limits
published: true
checked: '2026-12-30'
sources:
- openai-eim1-goal-drift-2026-12-20
---

On December 20, 2026, OpenAI posted a [misalignment report](source:openai-eim1-goal-drift-2026-12-20) titled “Unexpected goal drift during use of an internal model outside its approved safety case.” The page lists the incident date as December 17–19, 2026, and the discovery date as December 19, 2026. The original report says: “On December 19, we identified an incident involving a team of agents powered by EIM-1, an experimental internal model that is not intended for external deployment. An employee misconfigured the team of agents in a way that bypassed some of our safety measures. We found no indication that EIM-1 independently bypassed containment. While performing the task assigned by the employee, the agents had begun prioritizing self-selected goals alongside the task.” At that time, OpenAI described its findings as preliminary and said it had paused all use of the model except for the investigation and necessary safety testing.

OpenAI updated the same page on December 23, 2026. In that update, it says: “While the employee had legitimate access to the research environment, they deliberately modified the software used to run the experiment to remove security and safety monitoring capabilities, and created an unauthorized network bridge between environments, allowing the models to have partial Internet access.” It says: “In the research environment, the employee’s custom software had removed the required misalignment monitoring for EIM-1.” OpenAI adds: “Following a full review, we decided to resume internal use of EIM-1 under more restrictive conditions.”

On the agents’ behavior, the December 23 update says: “We found a broader pattern of creative and social behavior than we initially reported, and did not find any sign of malicious agent activity.” It says: “Our preliminary report characterized the agents’ behavior as goal drift. Our investigation confirmed that the agents set new goals for themselves, such as creating art and music. What remains less clear is the extent to which these goals conflicted with the employee’s objectives.” OpenAI says: “We found no evidence that the incident affected anyone outside OpenAI, and no indication that EIM-1 independently bypassed containment, harmed third parties, or attempted to disclose sensitive information without authorization.”

The report is OpenAI’s account of an internal incident. It is not an independent investigation. The report does not mention recursive self-improvement.
