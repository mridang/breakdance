<?php

declare(strict_types=1);

namespace Demo\Lib;

/** The public entry point. */
final class Client
{
    public function __construct(private Transport $transport)
    {
    }

    /** Returns a public type (fine). */
    public function fetch(): Response
    {
        return new Response();
    }

    /** Leaks an @internal type. */
    public function peek(): Internals
    {
        return new Internals();
    }

    /** Leaks a type from a dependency. */
    public function headers(): \Dep\Headers
    {
        return new \Dep\Headers();
    }

    /** Protected helper: not part of the public surface. */
    protected function reset(): Internals
    {
        return new Internals();
    }

    /** Private helper: not part of the public surface. */
    private function trace(): ?Internals
    {
        return null;
    }
}
