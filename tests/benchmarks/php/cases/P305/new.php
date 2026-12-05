<?php

class TheClass {
    public $nonInternal;
    /** @internal */
    public $becameInternal;
    public $becameNonInternal;
    /** @internal */
    public $stayedInternal;
}