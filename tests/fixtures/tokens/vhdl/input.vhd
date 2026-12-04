-- zork comment
entity zork_ent is
  port (zork_in : in bit; zork_out : out bit);
end entity;

architecture zork_arch of zork_ent is
  signal zork_sig : bit;
begin
  zork_out <= zork_in;
  assert false report "zork text";
end architecture;
