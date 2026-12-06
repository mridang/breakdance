<?php
interface ParentInterface {
    public function parentMethod(): void;
}
interface ChildInterface extends ParentInterface {}