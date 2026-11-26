# frozen_string_literal: true
# Emits public-API JSON from YARD registry (+ RBS signatures when sig/ exists).
# usage: ruby emit.rb <project_root> <out.json> [lib_glob] [sig_dir]
require 'json'
Encoding.default_external = Encoding::UTF_8
Encoding.default_internal = Encoding::UTF_8
require 'yard'
require 'rbs'

root, out, glob, sigdir = ARGV
glob ||= 'lib/**/*.rb'
sigdir ||= 'sig'
Dir.chdir(root)

YARD::Registry.clear
YARD.parse(Dir[glob])

def tags(o)
  o.tags.map { |t| { tag: t.tag_name, name: t.name, types: t.types, text: t.text } }
end

def meth(m)
  {
    name: m.name.to_s, scope: m.scope.to_s, visibility: m.visibility.to_s,
    path: m.path, file: m.file, line: m.line,
    params: (m.parameters || []).map { |n, d| { name: n, default: d } },
    explicit: m.explicit, dynamic: m.dynamic?, alias_of: (m.is_alias? ? m.namespace.aliases[m]&.to_s : nil),
    attr: m.is_attribute?, deprecated: !m.tag(:deprecated).nil?,
    docstring: m.docstring.to_s, tags: tags(m)
  }
end

objs = YARD::Registry.all(:module, :class).map do |c|
  {
    kind: c.type.to_s, path: c.path, file: c.file, line: c.line,
    superclass: (c.respond_to?(:superclass) ? c.superclass&.path : nil),
    includes: c.instance_mixins.map(&:path), extends: c.class_mixins.map(&:path),
    prepends: (c.respond_to?(:mixins) ? c.mixins(:prepend).map(&:path) : []),
    docstring: c.docstring.to_s, tags: tags(c),
    constants: c.constants(inherited: false).map { |k| { name: k.name.to_s, value: k.value, visibility: k.visibility.to_s, docstring: k.docstring.to_s } },
    methods: c.meths(inherited: false, included: false).map { |m| meth(m) },
    attributes: c.attributes.map { |scope, h| h.map { |n, rw| { scope: scope.to_s, name: n.to_s, read: !rw[:read].nil?, write: !rw[:write].nil? } } }.flatten
  }
end

rbs = []
if File.directory?(sigdir)
  files = Dir["#{sigdir}/**/*.rbs"]
  files.each do |f|
    begin
      _, _, decls = RBS::Parser.parse_signature(RBS::Buffer.new(content: File.read(f), name: f))
    rescue StandardError => e
      rbs << { file: f, error: e.message }
      next
    end
    walk = lambda do |d, ns|
      case d
      when RBS::AST::Declarations::Class, RBS::AST::Declarations::Module
        full = "#{ns}::#{d.name}".sub(/\A::/, '')
        section = :public # `private` / `public` markers apply to the members after them
        members = d.members.map do |m|
          case m
          when RBS::AST::Members::Private then section = :private; { member: 'private' }
          when RBS::AST::Members::Public then section = :public; { member: 'public' }
          when RBS::AST::Members::MethodDefinition
            { member: 'method', name: m.name.to_s, kind: m.kind.to_s, visibility: (m.visibility || section).to_s,
              overloads: m.overloads.map { |o| o.method_type.to_s }, deprecated: m.annotations.any? { |a| a.string =~ /deprecated/ } }
          when RBS::AST::Members::Include then { member: 'include', name: m.name.to_s }
          when RBS::AST::Members::Extend then { member: 'extend', name: m.name.to_s }
          when RBS::AST::Members::Prepend then { member: 'prepend', name: m.name.to_s }
          when RBS::AST::Members::AttrReader, RBS::AST::Members::AttrWriter, RBS::AST::Members::AttrAccessor
            { member: m.class.name.split('::').last.downcase, name: m.name.to_s, type: m.type.to_s, visibility: (m.visibility || section).to_s }
          when RBS::AST::Members::InstanceVariable, RBS::AST::Members::ClassVariable then nil
          when RBS::AST::Members::Alias then { member: 'alias', name: m.new_name.to_s, old: m.old_name.to_s }
          else nil
          end
        end.compact
        rbs << { kind: d.is_a?(RBS::AST::Declarations::Class) ? 'class' : 'module', name: full, file: f,
                 superclass: (d.respond_to?(:super_class) ? d.super_class&.name&.to_s : nil),
                 type_params: d.type_params.map { |p| p.name.to_s }, members: members }
        d.members.each { |m| walk.call(m, full) if m.is_a?(RBS::AST::Declarations::Base) }
      when RBS::AST::Declarations::Interface
        rbs << { kind: 'interface', name: "#{ns}::#{d.name}".sub(/\A::/, ''), file: f }
      when RBS::AST::Declarations::Constant
        rbs << { kind: 'constant', name: "#{ns}::#{d.name}".sub(/\A::/, ''), type: d.type.to_s, file: f }
      when RBS::AST::Declarations::TypeAlias
        rbs << { kind: 'type_alias', name: "#{ns}::#{d.name}".sub(/\A::/, ''), type: d.type.to_s, file: f }
      end
    end
    decls.each { |d| walk.call(d, '') }
  end
end

File.write(out, JSON.pretty_generate(format_version: 1, yard_version: YARD::VERSION, rbs_version: RBS::VERSION,
                                      yard: objs, rbs: rbs))
puts "yard objs=#{objs.size} rbs decls=#{rbs.size}"
