function out = pi_groups(varargin)
% PI_GROUPS Call the C pi_groups function.
% Usage: out = ricemath.dimensional.pi_groups(vars, repeating)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: dimensionless real array or a struct with C field names.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dimensional_call('pi_groups', varargin{:});
end
