<?php

namespace {
   function changed($a = 2) {}
   function defaultAdded($a = 1) {}
   function defaultRemoved($a) {}
   function defaultTypeChanged($a = 1) {}
   function notChanged($a = 1, $b = 2, $c = 3) {}
   function namesChanged($d = 1, $e = 2, $f = 3) {}
   function orderChanged($c = 3, $b = 2, $a = 1) {}
   function positionOfOptionalParameterChanged($a, $b = 2, $c = 1) {}
   class C {
       static function changed1($a = 2) {}
       function changed2($a = 2) {}
       function notChangedNewInitializer($a = new stdClass()) {}
       function notChangedNewEnum($a = D::A) {}
       function changedNewEnumAndNewInitializer($a = D::A, $b = new stdClass()) {}
       function changedRemovedNewEnumAndNewInitializer() {}
  }
   enum D: string {
        case A = 'A';
   }
}