<?php

trait PropertyTrait {
    protected $testProperty;
}

class TestClass
{
    use PropertyTrait;
}