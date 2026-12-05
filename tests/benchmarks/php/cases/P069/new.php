<?php
interface ParentInterface {}
abstract class ParentClass {
    public function keptMethod(): void {}
}
abstract class ChildClass extends ParentClass implements ParentInterface {}