// zork line comment
/* zork /* nested */ block comment */
actor Main
  """zork doc string"""
  new create(env: Env) =>
    let zork = "zork string"
    env.out.print(zork)
