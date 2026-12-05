<?php

class TheClass {
    public const publicOverrideableToFinal = 'value';
    final public const publicFinalToOverrideable = 'value';
    public const publicOverrideableToOverrideable = 'value';
    final public const publicFinalToFinal = 'value';

    protected const protectedOverrideableToFinal = 'value';
    final protected const protectedFinalToOverrideable = 'value';
    protected const protectedOverrideableToOverrideable = 'value';
    final protected const protectedFinalToFinal = 'value';
}