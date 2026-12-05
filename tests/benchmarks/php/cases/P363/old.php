<?php

class TheClass {
    public $publicNoDocblockToNoDocblock;
    public $publicNoDocblockToDocblock;
    
    /**
     * Hi
     */
    public $publicNoTypeDocblockToDocblock;
    
    /**
     * @var int
     */
    public $publicDocblockToSameDocblock;
    
    /**
     * @var int
     */
    public $publicDocblockToDifferentDocblock;
    
    /**
     * @var int
     */
    public $publicDocblockToNoDocblock;
    
    /**
     * @var int|float
     */
    public $publicCompositeTypeDocblockToSameTypeDocblock;
    
    /**
     * @var int|float
     */
    public $publicCompositeTypeDocblockToSameTypeDocblockWithDifferentSorting;
    
    /**
     * @var int|float
     */
    public $publicCompositeTypeDocblockToDifferentCompositeTypeDocblock;
    
    /**
     * @var int
     */
    private $privateDocblockToDifferentDocblock;
    
    /**
     * @var int|int
     */
    private $duplicatePropertyTypesBeingDeduplicatedAreNotBcBreaks;
    
    /**
     * @var int
     */
    private $propertyTypeBeingDuplicatedAreNotBcBreaks;

    /**
     * @var GenericType<T1, T2>
     */ 
    public $propertyWithComplexDocblockThatCannotBeParsed;
    
    /**
     * @var int
     */
    public $propertyWithDocblockTypeHintChangeToNativeTypeHint;
    
    /**
     * @var int
     */
    public $propertyWithDocblockTypeHintChangeToNativeTypeHintAndTypeChange;

    public int $propertyWithDeclaredTypeRemoved;
}