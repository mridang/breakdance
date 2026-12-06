<?php

namespace {
   function & valueToReference() {}
   function referenceToValue() {}
   function valueToValue() {}
   function & referenceToReference() {}
}

namespace N1 {
   class C {
       static function & changed1() {}
       function & changed2() {}
   }
}