# zork comment
class ZorkType
  attr_reader :zork_field

  def zork_fn(zork_param)
    zork_value = "zork text"
    { zork_key: zork_value, other: zork_param }
  end
end
