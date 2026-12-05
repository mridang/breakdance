<?php

class TheClass {
    public $nonInternal;
    public $becameInternal;
    /** @internal */
    public $becameNonInternal;
    /** @internal */
    public $stayedInternal;
}