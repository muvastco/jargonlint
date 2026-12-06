xquery version "3.1";
(: zork comment (: nested :) :)
declare namespace zork = "http://example.com/zork";
declare function local:zork($items as item()*) as xs:string {
  string-join(for $item in $items return $item/@name, "zork text")
};
let $zork := doc('zork.xml')//zork:entry
return <list>{ local:zork($zork) }</list>
