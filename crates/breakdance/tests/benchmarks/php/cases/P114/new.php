<?php

namespace TheNamespace;

use NoDiscard as ImportedNoDiscard;

function untouched() {}
#[\NoDiscard]
function becameNoDiscard() {}
function noLongerNoDiscard() {}
#[\NoDiscard]
function stillNoDiscard() {}
#[\nodiscard]
function becameNoDiscardWithDifferentCasing() {}
#[ImportedNoDiscard]
function becameNoDiscardViaImport() {}
#[NoDiscard]
function markedWithUnrelatedAttribute() {}