<?php

namespace {
   function changed($a = 1) {}
   function defaultAdded($a) {}
   function defaultRemoved($a = null) {}
   function defaultTypeChanged($a = '1') {}
   function notChanged($a = 1, $b = 2, $c = 3) {}
   function namesChanged($a = 1, $b = 2, $c = 3) {}
   function orderChanged($a = 1, $b = 2, $c = 3) {}
   function positionOfOptionalParameterChanged($a = 2, $b, $c = 1) {}
   class C {
       static function changed1($a = 1) {}
       function changed2($a = 1) {}
       function notChangedNewInitializer($a = new stdClass()) {}
       function notChangedNewEnum($a = D::A) {}
       function changedNewEnumAndNewInitializer() {}
       function changedRemovedNewEnumAndNewInitializer($a = D::A, $b = new stdClass()) {}
   }
    enum D: string {
        case A = 'A';
    }
}