<?php

class A {}
class B {}
class C {}
class D extends C {}
interface IA {}
interface IB {}
interface IC extends IA {}
interface ID extends IB, IE {}
interface IE {}
interface IG {}
class ClassWithNoAncestors {}
class ClassWithAddedAncestors extends A {}
class ClassWithAddedInterface implements IA {}
class ClassWithRemovedAncestor {}
class ClassWithRemovedIndirectAncestor extends B {}
class ClassWithRemovedVeryIndirectAncestor extends D {}
class ClassWithRemovedInterface {}
class ClassWithRemovedIndirectInterface implements IB {}
class ClassWithRemovedVeryIndirectInterface implements ID {}
class ClassWithInvertedInterfaceNames implements IG, IE {}