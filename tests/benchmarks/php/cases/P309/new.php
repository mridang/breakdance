<?php

class TheClass {
    public readonly int $publicMutableToReadonly;
    public int $publicReadonlyToMutable;
    public int $publicMutableToMutable;
    public readonly int $publicReadonlyToReadonly;

    protected readonly int $protectedMutableToReadonly;
    protected int $protectedReadonlyToMutable;
    protected int $protectedMutableToMutable;
    protected readonly int $protectedReadonlyToReadonly;

    private readonly int $privateMutableToReadonly;
    private int $privateReadonlyToMutable;
    private int $privateMutableToMutable;
    private readonly int $privateReadonlyToReadonly;

    public function __construct(
        public readonly int $promotedMutableToReadonly,
        public int $promotedReadonlyToMutable,
    ) {}
}

readonly class ClassBecomingReadonly {
    public int $mutableToReadonlyThroughClass;
    public int $readonlyToReadonlyThroughClass;
}

class ClassNoLongerReadonly {
    public int $readonlyThroughClassToMutable;
}