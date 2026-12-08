{* zork comment *}
<h1 title="zork title">{$zorkTitle}</h1>
{foreach $zorkItems as $zorkItem}
<p>Some zork text {$zorkItem.name}.</p>
{/foreach}
{include file="main.tpl"}
