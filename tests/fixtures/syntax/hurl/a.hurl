# zork comment
POST https://example.com/api
{
  "zorkName": "zork string"
}
HTTP 200
[Asserts]
jsonpath "$.zorkName" == "zork other"
