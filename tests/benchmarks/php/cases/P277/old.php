<?php

class TheClass {
    public function addedParameter() {}
    public function addedTwoParameters() {}
    public function addedAnotherParameter(int $one) {}
    public function noParameters() {}
    public function twoParams(int $one, int $two) {}
    private function privateMethod() {}
    public function removedParameter(int $one, array $options = []) {}
    public function renamedVariadicParameter(int $one, int ...$two) {}
    public function addedVariadicParameter(int $one) {}
    public function addedParameterBeforeVariadicParameter(int $one, int ...$two) {}
    public function variadicParameterBecameRegularParameter(int $one, int ...$two) {}
    public function __construct(int $one) {}
}