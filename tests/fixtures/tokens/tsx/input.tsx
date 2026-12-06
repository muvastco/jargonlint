// zork comment
interface ZorkType {
  zorkField: string;
}

function zorkFunc(zorkParam: ZorkType) {
  const zorkLocal = "zork text";
  return <div title={zorkLocal}>{zorkParam.zorkField}</div>;
}
