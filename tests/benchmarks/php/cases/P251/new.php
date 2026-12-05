<?php

abstract class TheClass {
    public final function publicOverrideableToFinal() {}
    public function publicFinalToOverrideable() {}
    public function publicOverrideableToOverrideable() {}
    public final function publicFinalToFinal() {}
    
    protected final function protectedOverrideableToFinal() {}
    protected function protectedFinalToOverrideable() {}
    protected function protectedOverrideableToOverrideable() {}
    protected final function protectedFinalToFinal() {}
    
    private final function privateOverrideableToFinal() {}
    private function privateFinalToOverrideable() {}
    private function privateOverrideableToOverrideable() {}
    private final function privateFinalToFinal() {}
}