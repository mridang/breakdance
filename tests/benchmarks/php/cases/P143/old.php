<?php

function changed(int $a, int $b) {}
function untouched(int $a, int $b) {}
/** @no-named-arguments */
function changedButAnnotated(int $a, int $b) {}
/** @no-named-arguments */
function removingAnnotation(int $a, int $b) {}
function addingAnnotation(int $a, int $b) {}
function addedArgumentsShouldNotBeDetected($a, $b) {}
function removedArgumentsShouldNotBeDetected($a, $b, $c) {}
function changedVariadic(int $a, int ...$b) {}
function changedToVariadic(int $a, int $b) {}
function changedFromVariadic(int $a, int ...$b) {}