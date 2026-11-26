# frozen_string_literal: true

module Dep
  # A dependency type that must not leak through the library API.
  class Headers
    # @param name [String]
    # @return [String, nil]
    def get(name)
      nil
    end
  end
end
