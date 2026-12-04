//! The phpDocumentor `structure.xml` fixture that the XML tests read.

/// Shaped like phpDocumentor 3.10 `structure.xml`: a `file` holds declarations, a class holds
/// its members, and every member carries its own docblock.
pub(crate) const FIXTURE: &str = r#"<?xml version="1.0"?>
<project name="Documentation">
  <file path="One.php" hash="a">
<class final="true" abstract="false" namespace="\N1" line="3">
  <name>C</name>
  <full_name>\N1\C</full_name>
  <docblock   line="3"><description>First &amp; only &lt;one&gt;.</description><long-description
></long-description></docblock>
  <implements>\N1\Iface</implements>
  <extends>\N1\Base</extends>
  <constant namespace="\N1\C" line="2" visibility="public">
    <name>K</name><full_name>\N1\C::K</full_name><value>3</value>
    <docblock line="2"><description></description><long-description></long-description></docblock>
  </constant>
  <property namespace="\N1\C" line="4" visibility="private">
    <name>x</name><full_name>\N1\C::$x</full_name><default>null</default>
    <docblock line="4"><description></description><long-description></long-description>
      <tag name="var" description="the count" type="?int"/></docblock>
  </property>
  <method final="false" abstract="false" static="true" namespace="\N1\C" line="5"
  visibility="public" returnByReference="false">
    <name>make</name><full_name>\N1\C::make()</full_name><value></value>
    <argument line="5" by_reference="false">
      <name>count</name><default>0</default><type>int</type>
    </argument>
    <argument line="5" by_reference="true">
      <name>sink</name><default></default><type>array&lt;string,string&gt;</type>
    </argument>
    <docblock line="5"><description>Build one.</description><long-description></long-description>
      <tag name="param" description="how many" variable="count" type="int"/>
      <tag name="return" description="the instance" type="\N1\C|null"/>
      <tag name="throws" description="when bad" type="\RuntimeException"/>
      <tag name="deprecated" description="4.0 use other()"/>
    </docblock>
  </method>
  <method final="false" abstract="false" static="false" namespace="\N1\Base" line="9"
  visibility="public" returnByReference="false">
    <name>inherited</name><full_name>\N1\Base::inherited()</full_name><value></value>
    <inherited_from>\N1\Base</inherited_from>
    <docblock line="9"><description></description><long-description></long-description></docblock>
  </method>
</class>
  </file>
  <file path="Four.php" hash="b">
<class final="false" abstract="true" namespace="\N4" line="7">
  <name>C</name>
  <full_name>\N4\C</full_name>
  <docblock line="7"><description></description><long-description></long-description>
    <tag name="internal" description=""/></docblock>
  <method final="false" abstract="true" static="false" namespace="\N4\C" line="8"
  visibility="protected" returnByReference="false">
    <name>__construct</name><full_name>\N4\C::__construct()</full_name><value></value>
    <docblock line="8"><description></description><long-description></long-description>
      <tag name="template" description="T of \N4\Base"/></docblock>
  </method>
</class>
  </file>
</project>
"#;
