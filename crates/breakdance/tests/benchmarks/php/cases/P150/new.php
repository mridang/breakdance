<?php

namespace {
   function changed(float $a, float $b) {}
   function untouched(int $a, int $b) {}
}

namespace N1 {
   class A {}
   function changed(\N2\A $a, \N2\A $b) {}
   function untouched(A $a, A $b) {}
}

namespace N2 {
   class A {}
   function changed(\N3\A $b) {}
   function untouched(A $a, A $b) {}
}

namespace N3 {
   class A {}
   function changed(int $d, int $e, int $f) {}
   function untouched(?int $a, ?int $b) {}
}

namespace N4 {
   class C {
       static function changed1(int $a, int $b) {}
       function changed2(int $a, int $b) {}
   }
}

namespace N5 {
   class C {
       function __construct(int|string $a) {}
   }

   abstract class D {
       abstract function __construct(int|string $a);
   }

   interface E {
       function __construct(int|string $a);
   }
}