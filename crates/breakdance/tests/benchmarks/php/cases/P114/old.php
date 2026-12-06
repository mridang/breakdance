<?php

namespace TheNamespace;

function untouched() {}
function becameNoDiscard() {}
#[\NoDiscard]
function noLongerNoDiscard() {}
#[\NoDiscard]
function stillNoDiscard() {}
function becameNoDiscardWithDifferentCasing() {}
function becameNoDiscardViaImport() {}
function markedWithUnrelatedAttribute() {}