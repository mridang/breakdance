<?php
// usage: php dump-api.php <project-root> <src-dir> <out.json>   (run with the tool's vendor autoload)
require __DIR__ . '/vendor/autoload.php';
use Roave\BetterReflection\BetterReflection;
use Roave\BetterReflection\Reflector\DefaultReflector;
use Roave\BetterReflection\SourceLocator\Type\{AggregateSourceLocator,DirectoriesSourceLocator,AutoloadSourceLocator,PhpInternalSourceLocator};
use Roave\BetterReflection\SourceLocator\Type\Composer\Psr\Psr4Mapping;
[, $root, $src, $out] = $argv;
require $root.'/vendor/autoload.php'; // project deps, so parents/interfaces from vendor resolve
$br = new BetterReflection(); $ast = $br->astLocator();
$sl = new AggregateSourceLocator([new DirectoriesSourceLocator([$root.'/'.$src], $ast), new AutoloadSourceLocator($ast), new PhpInternalSourceLocator($ast, $br->sourceStubber())]);
$r = new DefaultReflector($sl);
$t = fn($x) => $x === null ? null : (string)$x;
function ty($x){ if($x===null) return null; $c=get_class($x);
 return ['type'=>(string)$x,'kind'=>(new ReflectionClass($c))->getShortName(),'nullable'=>$x->allowsNull()]; }
function attrs($o){ $a=[]; foreach($o->getAttributes() as $at) $a[]=['name'=>$at->getName(),'args'=>array_map(fn($v)=>is_scalar($v)||$v===null?$v:gettype($v),$at->getArguments())]; return $a; }
function mods($o){ return ['static'=>$o->isStatic(),'abstract'=>method_exists($o,'isAbstract')&&$o->isAbstract(),'final'=>method_exists($o,'isFinal')&&$o->isFinal()]; }
function vis($o){ return $o->isPublic()?'public':($o->isProtected()?'protected':'private'); }
function doc($o){ $d=$o->getDocComment(); return $d?:null; }
$res=[];
foreach ($r->reflectAllClasses() as $c) {
  $e=['name'=>$c->getName(),'kind'=>$c->isInterface()?'interface':($c->isTrait()?'trait':($c->isEnum()?'enum':'class')),
   'abstract'=>$c->isAbstract(),'final'=>$c->isFinal(),'readonly'=>method_exists($c,'isReadOnly')&&$c->isReadOnly(),
   'file'=>str_replace(realpath($root).'/','',$c->getFileName()),'extends'=>$c->getParentClassName(),
   'implements'=>array_keys($c->getImmediateInterfaces()),'traits'=>$c->getTraitNames(),'docComment'=>doc($c),'attributes'=>attrs($c),'deprecated'=>$c->isDeprecated()];
  if($c->isEnum() && method_exists($c,"getCases")) { $e['backingType']=ty($c->getBackingType()); $e['cases']=array_map(fn($k)=>['name'=>$k->getName(),'value'=>$k->getValue()],array_values($c->getCases())); }
  $e['constants']=[]; foreach($c->getImmediateConstants() as $k){ if($k instanceof \Roave\BetterReflection\Reflection\ReflectionEnumCase)continue; $e['constants'][]=['name'=>$k->getName(),'visibility'=>vis($k),'final'=>$k->isFinal(),'type'=>ty($k->getType()),'value'=>$k->getValue(),'docComment'=>doc($k),'deprecated'=>$k->isDeprecated(),'attributes'=>attrs($k)]; }
  $e['properties']=[]; foreach($c->getImmediateProperties() as $p){ $e['properties'][]=['name'=>$p->getName(),'visibility'=>vis($p),'static'=>$p->isStatic(),'readonly'=>$p->isReadOnly(),'promoted'=>$p->isPromoted(),'type'=>ty($p->getType()),'hasDefault'=>$p->hasDefaultValue(),'default'=>$p->hasDefaultValue()?(is_scalar($p->getDefaultValue())||$p->getDefaultValue()===null||is_array($p->getDefaultValue())?$p->getDefaultValue():'<expr>'):null,'docComment'=>doc($p),'deprecated'=>$p->isDeprecated(),'attributes'=>attrs($p)]; }
  $e['methods']=[]; foreach($c->getImmediateMethods() as $m){ $ps=[]; foreach($m->getParameters() as $p){ $ps[]=['name'=>$p->getName(),'position'=>$p->getPosition(),'type'=>ty($p->getType()),'optional'=>$p->isOptional(),'variadic'=>$p->isVariadic(),'byRef'=>$p->isPassedByReference(),'promoted'=>$p->isPromoted(),'default'=>$p->isDefaultValueAvailable()?($p->isDefaultValueConstant()?['const'=>$p->getDefaultValueConstantName()]:['value'=>$p->getDefaultValue()]):null,'attributes'=>attrs($p)]; }
   $e['methods'][]=['name'=>$m->getName(),'visibility'=>vis($m)]+mods($m)+['returnByRef'=>$m->returnsReference(),'returnType'=>ty($m->getReturnType()),'parameters'=>$ps,'docComment'=>doc($m),'deprecated'=>$m->isDeprecated(),'attributes'=>attrs($m),'line'=>($m->getFileName()?$m->getStartLine():null),'synthetic'=>!$m->getFileName()]; }
  $res[]=$e;
}
usort($res,fn($a,$b)=>strcmp($a['name'],$b['name']));
// Namespace-level functions defined under the source root (internal stubs are skipped).
$fns=[]; foreach ($r->reflectAllFunctions() as $f) {
  if ($f->isInternal() || !$f->getFileName() || !str_starts_with($f->getFileName(), realpath($root.'/'.$src).'/')) continue;
  $ps=[]; foreach($f->getParameters() as $p){ $ps[]=['name'=>$p->getName(),'position'=>$p->getPosition(),'type'=>ty($p->getType()),'optional'=>$p->isOptional(),'variadic'=>$p->isVariadic(),'byRef'=>$p->isPassedByReference(),'promoted'=>false,'default'=>$p->isDefaultValueAvailable()?($p->isDefaultValueConstant()?['const'=>$p->getDefaultValueConstantName()]:['value'=>$p->getDefaultValue()]):null,'attributes'=>attrs($p)]; }
  $fns[]=['name'=>$f->getName(),'returnByRef'=>$f->returnsReference(),'returnType'=>ty($f->getReturnType()),'parameters'=>$ps,'docComment'=>doc($f),'deprecated'=>$f->isDeprecated(),'attributes'=>attrs($f),'line'=>$f->getStartLine(),'synthetic'=>false];
}
usort($fns,fn($a,$b)=>strcmp($a['name'],$b['name']));
file_put_contents($out,json_encode(['tool'=>'roave/better-reflection','classes'=>$res,'functions'=>$fns],JSON_PRETTY_PRINT|JSON_UNESCAPED_SLASHES|JSON_PARTIAL_OUTPUT_ON_ERROR));
echo count($res)," symbols\n";
