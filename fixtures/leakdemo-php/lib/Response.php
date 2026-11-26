<?php

declare(strict_types=1);

namespace Demo\Lib;

/** A public result type. */
final class Response
{
    public function __construct(public readonly int $status = 200)
    {
    }
}
