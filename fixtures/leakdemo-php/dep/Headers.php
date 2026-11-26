<?php

declare(strict_types=1);

namespace Dep;

/** An exported type of the dependency package. */
final class Headers
{
    /** @param array<string, string> $items */
    public function __construct(private array $items = [])
    {
    }

    public function get(string $name): ?string
    {
        return $this->items[$name] ?? null;
    }
}
