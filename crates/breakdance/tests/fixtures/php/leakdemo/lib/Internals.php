<?php

declare(strict_types=1);

namespace Demo\Lib;

/**
 * Internal state of a Client. Not part of the public API.
 *
 * @internal
 */
final class Internals
{
    private int $hits = 0;

    public function hit(): int
    {
        return ++$this->hits;
    }
}
