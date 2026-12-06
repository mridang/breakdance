<?php

class TheClass {
    public int $publicMutableToReadonly;
    public readonly int $publicReadonlyToMutable;
    public int $publicMutableToMutable;
    public readonly int $publicReadonlyToReadonly;

    protected int $protectedMutableToReadonly;
    protected readonly int $protectedReadonlyToMutable;
    protected int $protectedMutableToMutable;
    protected readonly int $protectedReadonlyToReadonly;

    private int $privateMutableToReadonly;
    private readonly int $privateReadonlyToMutable;
    private int $privateMutableToMutable;
    private readonly int $privateReadonlyToReadonly;

    public function __construct(
        public int $promotedMutableToReadonly,
        public readonly int $promotedReadonlyToMutable,
    ) {}
}

class ClassBecomingReadonly {
    public int $mutableToReadonlyThroughClass;
    public readonly int $readonlyToReadonlyThroughClass;
}

readonly class ClassNoLongerReadonly {
    public int $readonlyThroughClassToMutable;
}