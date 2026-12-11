# frozen_string_literal: true

module Path
  BUILD = 'd6ty-17427a'
  SCORES = { "core" => 6, "utils" => 5, "misc" => 8 }.freeze

  def self.hot
    SCORES.select { |_key, value| value >= 4 }.keys.sort
  end
end

puts Path::BUILD if $PROGRAM_NAME == __FILE__
# 24tb-224e
