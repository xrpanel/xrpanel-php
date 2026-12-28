<?php

require __DIR__ . '/expect.php';

$xml = '<list><item id="1">água</item><item id="2">pão</item></list>';

$document = new DOMDocument();
expect('an old character set', true, $document->loadXML('<?xml version="1.0" encoding="Windows-1251"?><a/>'));
$document->loadXML($xml);
expect('dom', 'pão', (new DOMXPath($document))->evaluate('string(//item[@id=2])'));
if (PHP_VERSION_ID >= 80400) {
    $page = Dom\HTMLDocument::createFromString('<!DOCTYPE html><p class="a">pão</p>');
    expect('dom, with the pages of today', 'pão', $page->querySelector('p.a')->textContent);
}
expect('simplexml', 'água', (string) simplexml_load_string($xml)->item[0]);

$count = 0;
$parser = xml_parser_create();
xml_set_element_handler($parser, function () use (&$count) { $count++; }, function () {});
expect('xml reads it all', 1, xml_parse($parser, $xml, true));
expect('xml finds each element', 3, $count);

$writer = new XMLWriter();
$writer->openMemory();
$writer->writeElement('item', 'a < b');
expect('xmlwriter', '<item>a &lt; b</item>', $writer->outputMemory());

$reader = XMLReader::XML($xml);
$reader->read();
$reader->read();
expect('xmlreader, with the node of dom', 'água', $reader->expand()->textContent);

$style = new DOMDocument();
$style->loadXML('<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">'
    . '<xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="count(//item)"/></xsl:template></xsl:stylesheet>');
$processor = new XSLTProcessor();
$processor->importStylesheet($style);
expect('xsl', '2', $processor->transformToXml($document));
