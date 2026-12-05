<?php

class TheClass {
    final public const publicOverrideableToFinal = 'value';
    public const publicFinalToOverrideable = 'value';
    public const publicOverrideableToOverrideable = 'value';
    final public const publicFinalToFinal = 'value';

    final protected const protectedOverrideableToFinal = 'value';
    protected const protectedFinalToOverrideable = 'value';
    protected const protectedOverrideableToOverrideable = 'value';
    final protected const protectedFinalToFinal = 'value';
}