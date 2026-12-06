<?php

function changed(int $c, int $d) {}
function untouched(int $a, int $b) {}
/** @no-named-arguments */
function changedButAnnotated(int $c, int $d) {}
function removingAnnotation(int $a, int $b) {}
/** @no-named-arguments */
function addingAnnotation(int $a, int $b) {}
function addedArgumentsShouldNotBeDetected($a, $b, $c) {}
function removedArgumentsShouldNotBeDetected($a, $b) {}
function changedVariadic(int $a, int ...$c) {}
function changedToVariadic(int $a, int ...$c) {}
function changedFromVariadic(int $a, int $c) {}