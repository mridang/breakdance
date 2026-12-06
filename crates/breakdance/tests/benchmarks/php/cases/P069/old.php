<?php
trait ParentTrait {
    public function traitMethod(): void {}
}
interface GrandParentInterface {
    public function interfaceMethod(): void;
}
interface ParentInterface extends GrandParentInterface {}
abstract class ParentClass {
    use ParentTrait;
    public function publicMethod(): void {}
    protected function protectedMethod(): void {}
    public static function staticMethod(): void {}
    public function keptMethod(): void {}
}
abstract class ChildClass extends ParentClass implements ParentInterface {
    public function ownMethod(): void {}
}