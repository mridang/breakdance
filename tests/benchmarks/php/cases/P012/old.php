<?php

class A {}
class B extends A {}
class C extends A {}
class D extends C {}
interface IA {}
interface IB extends IA {}
interface IC extends IA {}
interface ID extends IB, IE {}
interface IE {}
interface IG {}
class ClassWithNoAncestors {}
class ClassWithAddedAncestors {}
class ClassWithAddedInterface {}
class ClassWithRemovedAncestor extends A {}
class ClassWithRemovedIndirectAncestor extends B {}
class ClassWithRemovedVeryIndirectAncestor extends D {}
class ClassWithRemovedInterface implements IA {}
class ClassWithRemovedIndirectInterface implements IB {}
class ClassWithRemovedVeryIndirectInterface implements ID {}
class ClassWithInvertedInterfaceNames implements IE, IG {}