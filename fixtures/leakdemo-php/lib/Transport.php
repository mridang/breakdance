<?php

declare(strict_types=1);

namespace Demo\Lib;

/** Sends requests. */
interface Transport
{
    public function send(string $path): Response;
}
