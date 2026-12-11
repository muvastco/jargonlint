---
type: llm
---

PASS if the response names each hit the lint found and says what it means. The hits are:

- a file name that is not kebab case
- one sentence that is too long and too hard to read
- one unknown word
- a symbol run that is not allowed

FAIL if a hit is missing, if the response only pastes the lint lines, or if it changed a file.
