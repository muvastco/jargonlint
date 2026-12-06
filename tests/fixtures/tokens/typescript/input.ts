// zork comment
interface ZorkType {
  zorkField: string;
}

function zorkFunc(zorkParam: ZorkType): string {
  const zorkLocal = "zork text";
  const obj = { zorkKey: zorkLocal };
  return obj.zorkKey + zorkParam.zorkField;
}
