# zork comment
defmodule ZorkType do
  defstruct zork_field: nil
  def zork_fn(zork_param) do
    zork_local = "zork text"
    {zork_local, zork_param}
  end
end
