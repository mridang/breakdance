<?php

abstract class TheClass {
    public function publicOverrideableToFinal() {}
    public final function publicFinalToOverrideable() {}
    public function publicOverrideableToOverrideable() {}
    public final function publicFinalToFinal() {}
    
    protected function protectedOverrideableToFinal() {}
    protected final function protectedFinalToOverrideable() {}
    protected function protectedOverrideableToOverrideable() {}
    protected final function protectedFinalToFinal() {}
    
    private function privateOverrideableToFinal() {}
    private final function privateFinalToOverrideable() {}
    private function privateOverrideableToOverrideable() {}
    private final function privateFinalToFinal() {}
}