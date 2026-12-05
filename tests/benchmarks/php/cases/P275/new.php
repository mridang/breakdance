<?php

class TheClass {
    public function addedParameter(array $options = []) {}
    public function addedTwoParameters(int $one, array $options = []) {}
    public function addedAnotherParameter(int $one, array $options = []) {}
    public function noParameters() {}
    public function twoParams(int $one, int $two) {}
    private function privateMethod(array $options = []) {}
    public function removedParameter(int $one) {}
    public function renamedVariadicParameter(int $one, int ...$three) {}
    public function addedVariadicParameter(int $one, int ...$two) {}
    public function addedParameterBeforeVariadicParameter(int $one, int $two, int ...$three) {}
    public function variadicParameterBecameRegularParameter(int $one, int $three) {}
    public function __construct(int $one, int $two, array $options = []) {}
}