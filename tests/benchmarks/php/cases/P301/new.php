<?php

class TheClass {
    public function publicMaintainedPublic() {}
    protected function publicReducedToProtected() {}
    private function publicReducedToPrivate() {}
    protected function protectedMaintainedProtected() {}
    private function protectedReducedToPrivate() {}
    public function protectedIncreasedToPublic() {}
    private function privateMaintainedPrivate() {}
    protected function privateIncreasedToProtected() {}
    public function privateIncreasedToPublic() {}
}