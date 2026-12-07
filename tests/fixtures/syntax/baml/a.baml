/// zork doc
class Zork {
  // zork comment
  name string @description("zork string")
}
function ZorkName(input: string) -> Zork {
  client "openai/gpt-4o"
  prompt #"
    Read the zork text: {{ input }}
  "#
}
